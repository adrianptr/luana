//! `luana-devctl`: what the end-to-end check in the development image needs (D-083).
//!
//! It makes `.pak` packages signed with a development key, installs them into the store
//! and sends one request to the broker socket. The keys come from a seed byte, so they are
//! public on purpose: this program exists only in development images (kas/dev.yml).
//!
//! ```text
//! luana-devctl make-pak <out> <id> <version> [seed]
//! luana-devctl install <state-dir> <pak> <level> [project-key-seed]
//! luana-devctl call <socket> <method> <params-json>
//! ```

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::ExitCode;

use install::{SecurityLevel, Store, Trust, install};

fn seed(text: Option<&String>) -> Result<Option<u8>, String> {
    text.map(|text| text.parse::<u8>().map_err(|_| format!("bad seed {text}")))
        .transpose()
}

fn make_pak(args: &[String]) -> Result<(), String> {
    let [out, id, version, rest @ ..] = args else {
        return Err("make-pak <out> <id> <version> [seed]".into());
    };
    let bytes = match seed(rest.first())? {
        Some(seed) => testutil::signed(id, version, &testutil::key(seed)),
        None => testutil::unsigned(id, version),
    };
    std::fs::write(out, bytes).map_err(|err| format!("{out}: {err}"))
}

fn install_pak(args: &[String]) -> Result<(), String> {
    let [state_dir, pak, level, rest @ ..] = args else {
        return Err("install <state-dir> <pak> <level> [project-key-seed]".into());
    };
    let level = match level.as_str() {
        "high" => SecurityLevel::High,
        "medium" => SecurityLevel::Medium,
        "low" => SecurityLevel::Low,
        other => return Err(format!("bad level {other}")),
    };
    let project_keys = seed(rest.first())?
        .map(|seed| vec![testutil::key(seed).verifying_key().to_bytes()])
        .unwrap_or_default();
    let store = Store::open(state_dir).map_err(|err| err.to_string())?;
    // A development install: the user's consent is given by running this command.
    let done = install(
        &store,
        Path::new(pak),
        &Trust { project_keys },
        level,
        &|_| true,
    )
    .map_err(|err| err.to_string())?;
    println!("installed {} ({:?})", done.id, done.record.state);
    Ok(())
}

fn call(args: &[String]) -> Result<(), String> {
    let [socket, method, params] = args else {
        return Err("call <socket> <method> <params-json>".into());
    };
    let params: serde_json::Value =
        serde_json::from_str(params).map_err(|err| format!("params: {err}"))?;
    let request = serde_json::json!({ "id": 1, "method": method, "params": params });
    let mut stream = UnixStream::connect(socket).map_err(|err| format!("{socket}: {err}"))?;
    writeln!(stream, "{request}").map_err(|err| err.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|err| err.to_string())?;
    print!("{line}");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((command, rest)) if command == "make-pak" => make_pak(rest),
        Some((command, rest)) if command == "install" => install_pak(rest),
        Some((command, rest)) if command == "call" => call(rest),
        _ => Err("usage: luana-devctl make-pak | install | call".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("luana-devctl: {why}");
            ExitCode::FAILURE
        }
    }
}
