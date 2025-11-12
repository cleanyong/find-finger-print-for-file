use clap::Parser;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process;

/// Simple CLI to print the SHA-256 of a file.
#[derive(Parser, Debug)]
#[command(
    name = "find-finger-print-for-file",
    about = "Compute the SHA-256 hash of a file"
)]
struct Args {
    /// Path to the file to hash.
    #[arg(value_name = "FILE")]
    file: PathBuf,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = Args::parse();
    let mut file = File::open(&args.file)
        .map_err(|err| format!("failed to open file {:?}: {err}", args.file))?;

    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buffer[..n]),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(format!("read error: {err}")),
        }
    }

    let digest = hasher.finalize();
    println!("{:x}", digest);

    Ok(())
}
