//! The socket loop. One connection at a time: a dialog blocks the others, which is what
//! a confirmation should do while a decision about the system is being made.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;

use serde_json::{Value, json};

use crate::core::Broker;
use crate::peer;

/// Longest request line.
const MAX_LINE: u64 = 64 * 1024;

/// Reads one line of at most [`MAX_LINE`] bytes; `None` at the end of the stream.
fn read_line<R: BufRead>(reader: &mut R) -> io::Result<Option<Result<String, ()>>> {
    let mut line = Vec::new();
    let count = reader
        .by_ref()
        .take(MAX_LINE + 1)
        .read_until(b'\n', &mut line)?;
    if count == 0 {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') {
        return Ok(Some(Err(())));
    }
    line.pop();
    Ok(Some(String::from_utf8(line).map_err(|_| ())))
}

fn serve_connection(broker: &mut Broker, stream: UnixStream) -> io::Result<()> {
    // Who is connected is read once, from the kernel, before anything is parsed.
    let who = peer::identify(&stream);
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    while let Some(line) = read_line(&mut reader)? {
        let response = match line
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        {
            Some(request) => broker.handle(&who, &request),
            None => {
                json!({ "id": null, "error": { "name": "BadRequest", "message": "not a request" } })
            }
        };
        writeln!(writer, "{response}")?;
    }
    Ok(())
}

/// Listens on `socket` and answers until the listener fails. The socket is open to every
/// local process: the kernel tells the broker who is calling, so the mode grants nothing.
pub fn serve(broker: &mut Broker, socket: &Path) -> io::Result<()> {
    match std::fs::remove_file(socket) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
        _ => {}
    }
    let listener = UnixListener::bind(socket)?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o666))?;
    for stream in listener.incoming() {
        // A broken connection ends that connection only.
        let _ = serve_connection(broker, stream?);
    }
    Ok(())
}
