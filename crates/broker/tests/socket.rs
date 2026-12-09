//! The socket loop and the audit log files, with a real Unix socket.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use broker::{Answer, AuditLog, Auth, Broker, ConfirmRequest, Executor, Parts, Ui};
use permissions::Permission;
use serde_json::{Value, json};

struct Nothing;
impl Ui for Nothing {
    fn confirm(&mut self, _: &ConfirmRequest<'_>) -> Answer {
        Answer::Refused
    }
    fn permissions_dialog(&mut self, _: &str, _: &[Permission]) -> Vec<Permission> {
        Vec::new()
    }
    fn ask_permission(&mut self, _: &str, _: &Permission) -> bool {
        false
    }
}
impl Auth for Nothing {
    fn check(&self, _: &str) -> bool {
        false
    }
}
impl Executor for Nothing {
    fn execute(&mut self, _: &str, _: &Value, _: &str) -> Result<Value, String> {
        Err("none".into())
    }
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("luana-socket-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_socket_answers_and_never_trusts_the_peer() {
    let dir = temp("serve");
    let socket = dir.join("broker.sock");
    let (state, path) = (dir.join("state"), socket.clone());
    std::thread::spawn(move || {
        let parts = Parts {
            ui: Box::new(Nothing),
            auth: Box::new(Nothing),
            executor: Box::new(Nothing),
            lists: Box::new(|_, _| false),
            clock: Box::new(|| 0),
        };
        let mut broker = Broker::open(&state, parts).unwrap();
        let _ = broker::serve(&mut broker, &path);
    });
    let stream = (0..100)
        .find_map(|_| {
            UnixStream::connect(&socket).ok().or_else(|| {
                std::thread::sleep(Duration::from_millis(20));
                None
            })
        })
        .expect("the broker is listening");
    let mut writer = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    let mut ask = |line: &[u8]| {
        writer.write_all(line).unwrap();
        let mut answer = String::new();
        reader.read_line(&mut answer).unwrap();
        serde_json::from_str::<Value>(&answer).unwrap()
    };

    // This test process is in no app's control group, so it is a stranger.
    let request = json!({ "id": 1, "method": "permissions.query", "params": {} });
    let answer = ask(format!("{request}\n").as_bytes());
    assert_eq!(answer["id"], 1);
    assert_eq!(answer["error"]["name"], "Unauthorized");
    assert_eq!(ask(b"not json\n")["error"]["name"], "BadRequest");
    assert_eq!(ask(&[0xff, 0xfe, b'\n'])["error"]["name"], "BadRequest");
    // A request line that is too long is refused; the connection goes on.
    let mut long = vec![b'a'; 70_000];
    long.push(b'\n');
    assert_eq!(ask(&long)["error"]["name"], "BadRequest");
    let mode = std::fs::metadata(&socket).unwrap();
    assert!(mode.file_type().is_socket_like());
    std::fs::remove_dir_all(dir).unwrap();
}

trait SocketLike {
    fn is_socket_like(&self) -> bool;
}
impl SocketLike for std::fs::FileType {
    fn is_socket_like(&self) -> bool {
        std::os::unix::fs::FileTypeExt::is_socket(self)
    }
}

#[test]
fn the_audit_log_rotates_and_keeps_five_files() {
    let dir = temp("audit");
    let path = dir.join("audit.log");
    let mut log = AuditLog::open_with(&path, 100).unwrap();
    for number in 0..60 {
        log.append(&format!("{{\"line\":{number:04}}}")).unwrap();
    }
    for name in [
        "audit.log",
        "audit.log.1",
        "audit.log.2",
        "audit.log.3",
        "audit.log.4",
    ] {
        assert!(dir.join(name).exists(), "{name}");
        assert!(
            std::fs::metadata(dir.join(name)).unwrap().len() <= 100,
            "{name}"
        );
    }
    assert!(
        !dir.join("audit.log.5").exists(),
        "only five files are kept"
    );
    let newest = std::fs::read_to_string(&path).unwrap();
    assert!(
        newest.contains("0059"),
        "the newest line is in the current file"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
