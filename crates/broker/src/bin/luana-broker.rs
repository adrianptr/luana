//! The broker daemon: `luana-broker <state-dir> <socket>`.
//!
//! Until the portal exists (Phase 5) there are no dialogs, so every confirmation is refused
//! and no password is accepted: a broker that cannot ask the user allows nothing that needs
//! asking. The operations that need helper programs answer "not available" until the
//! helpers exist.

use std::path::Path;
use std::process::ExitCode;

use broker::{Answer, Auth, Broker, ConfirmRequest, Executor, Parts, Ui};
use permissions::Permission;
use serde_json::Value;

struct NoUi;

impl Ui for NoUi {
    fn confirm(&mut self, _request: &ConfirmRequest<'_>) -> Answer {
        Answer::Refused
    }
    fn permissions_dialog(&mut self, _app: &str, _permissions: &[Permission]) -> Vec<Permission> {
        Vec::new()
    }
    fn ask_permission(&mut self, _app: &str, _permission: &Permission) -> bool {
        false
    }
}

struct NoAuth;

impl Auth for NoAuth {
    fn check(&self, _password: &str) -> bool {
        false
    }
}

struct NoHelpers;

impl Executor for NoHelpers {
    fn execute(&mut self, operation: &str, _args: &Value, _app: &str) -> Result<Value, String> {
        Err(format!("{operation} is not available yet"))
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [state_dir, socket] = arguments.as_slice() else {
        eprintln!("usage: luana-broker <state-dir> <socket>");
        return ExitCode::from(2);
    };
    let parts = Parts {
        ui: Box::new(NoUi),
        auth: Box::new(NoAuth),
        executor: Box::new(NoHelpers),
        lists: Box::new(|_, _| false),
        clock: Box::new(now),
    };
    let result = Broker::open(Path::new(state_dir), parts)
        .and_then(|mut broker| broker::serve(&mut broker, Path::new(socket)));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("luana-broker: {err}");
            ExitCode::FAILURE
        }
    }
}
