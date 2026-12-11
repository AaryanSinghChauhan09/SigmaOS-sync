#![forbid(unsafe_code)]
use sigmaos_sync::sync;
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: sync [FILE]...\n\nCommit cached writes to durable storage. With no FILE, sync all filesystems.\n\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    if args.is_empty() {
        sync();
    } else {
        for f in &args {
            if let Err(e) = sigmaos_sync::sync_file(f) {
                eprintln!("sync: cannot sync '{f}': {e}");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}
