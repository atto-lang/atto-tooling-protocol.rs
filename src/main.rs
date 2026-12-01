mod input;
use std::{io, process::ExitCode};

fn run() -> Result<(), String> {
    if std::env::args_os().len() != 1 {
        return Err("unexpected arguments".into());
    }
    let input = input::text(io::stdin().lock(), 1024 * 1024).map_err(|e| e.to_string())?;
    for event in atto_tooling_protocol::decode_stream(&input)? {
        println!("{event}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
