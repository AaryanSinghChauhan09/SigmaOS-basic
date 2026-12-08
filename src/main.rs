#![forbid(unsafe_code)]
//! sigmaos-basic — command-line front end for the SigmaOS BASIC
//! interpreter. Reads a .bas source file (or stdin with `-`) and runs it
//! deterministically: all output is produced by the program, input lines
//! may be supplied via `--input` for non-interactive runs.

use sigmaos_basic::eval::Program;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

const USAGE: &str = "\
usage: sigmaos-basic <file.bas|-> [--input LINE ...]

Run a SigmaOS BASIC program.

  file.bas   path to BASIC source; `-` reads the program from stdin
  --input    supply one INPUT line per flag (repeatable); after flags are
             exhausted the run fails with an input-exhausted error.

Examples:
  sigmaos-basic hello.bas
  printf '10 PRINT \"hi\"\\n20 END\\n' | sigmaos-basic -
  sigmaos-basic game.bas --input 42 --input Ada
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    let mut file: Option<String> = None;
    let mut inputs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--input" => {
                i += 1;
                match args.get(i) {
                    Some(v) => inputs.push(v.clone()),
                    None => {
                        eprintln!("sigmaos-basic: --input requires a value");
                        return ExitCode::from(2);
                    }
                }
            }
            a if a.starts_with("--input=") => {
                inputs.push(a.trim_start_matches("--input=").to_string());
            }
            a if a.starts_with('-') && a != "-" => {
                eprintln!("sigmaos-basic: unknown option: {a}");
                return ExitCode::from(2);
            }
            a => {
                if file.is_some() {
                    eprintln!("sigmaos-basic: unexpected argument: {a}");
                    return ExitCode::from(2);
                }
                file = Some(a.to_string());
            }
        }
        i += 1;
    }

    let Some(file) = file else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };

    let src = if file == "-" {
        let mut buf = String::new();
        match io::stdin().read_to_string(&mut buf) {
            Ok(_) => buf,
            Err(e) => {
                eprintln!("sigmaos-basic: failed to read stdin: {e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        match fs::read_to_string(&file) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("sigmaos-basic: cannot read {file}: {e}");
                return ExitCode::FAILURE;
            }
        }
    };

    let program = match Program::compile(&src) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("sigmaos-basic: {e}");
            return ExitCode::FAILURE;
        }
    };

    let input_refs: Vec<&str> = inputs.iter().map(String::as_str).collect();
    match program.run(&input_refs) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("sigmaos-basic: {e}");
            ExitCode::FAILURE
        }
    }
}
