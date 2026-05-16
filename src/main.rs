//! Command line front end for the checksum tool.
//!
//! The binary reads one file, applies the selected digest, and prints the
//! result as either a plain `cksum`-style line or a single JSON object.

mod checksums;
mod registry;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::checksums::to_hex;

const USAGE: &str = "\
usage: crc <file> [--algo crc32|adler32] [--json] [--list]

Compute a CRC-32 or Adler-32 checksum for a file.

options:
  --algo <name>  digest to apply (default: crc32)
  --json         print a JSON object instead of a plain line
  --list         print the registered algorithms and exit
  -h, --help     print this message and exit

exit codes:
  0  checksum printed
  1  file could not be read or the algorithm is unknown
  2  the command line could not be parsed";

/// Parsed representation of the command line.
pub struct Options {
    pub path: Option<PathBuf>,
    pub algo: String,
    pub json: bool,
    pub list: bool,
    pub help: bool,
}

/// Parse arguments without a third party crate.
pub fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut opts = Options {
        path: None,
        algo: registry::DEFAULT_ALGO.to_string(),
        json: false,
        list: false,
        help: false,
    };
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--algo" => {
                let value = iter
                    .next()
                    .ok_or_else(|| String::from("--algo requires a value"))?;
                opts.algo = value.to_lowercase();
            }
            "--json" => opts.json = true,
            "--list" => opts.list = true,
            "-h" | "--help" => opts.help = true,
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other => {
                if opts.path.is_some() {
                    return Err(format!("unexpected argument: {other}"));
                }
                opts.path = Some(PathBuf::from(other));
            }
        }
    }
    Ok(opts)
}

fn emit(opts: &Options) -> Result<(), String> {
    let spec = registry::lookup(&opts.algo)
        .ok_or_else(|| format!("unknown algorithm: {}", opts.algo))?;
    let path = opts
        .path
        .as_ref()
        .ok_or_else(|| String::from("no input file given"))?;
    let data = fs::read(path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    let hex = to_hex((spec.digest)(&data));
    if opts.json {
        println!(
            "{{\"file\":\"{}\",\"algo\":\"{}\",\"checksum\":\"{}\",\"bytes\":{}}}",
            path.display(),
            spec.name,
            hex,
            data.len()
        );
    } else {
        println!("{hex}  {}", path.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(args) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::from(2);
        }
    };
    if opts.help {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if opts.list {
        for spec in registry::names() {
            println!("{:<8} {} ({})", spec.name, spec.reference, spec.polynomial);
        }
        return ExitCode::SUCCESS;
    }
    match emit(&opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn defaults_are_applied() {
        let opts = parse_args(args(&[])).expect("parse");
        assert_eq!(opts.algo, "crc32");
        assert!(opts.path.is_none());
        assert!(!opts.json);
    }

    #[test]
    fn path_and_algorithm_are_captured() {
        let opts = parse_args(args(&["archive.bin", "--algo", "Adler32"])).expect("parse");
        assert_eq!(opts.algo, "adler32");
        assert_eq!(opts.path.unwrap().to_str(), Some("archive.bin"));
    }

    #[test]
    fn missing_value_is_an_error() {
        assert!(parse_args(args(&["--algo"])).is_err());
    }

    #[test]
    fn duplicate_paths_are_rejected() {
        assert!(parse_args(args(&["one.bin", "two.bin"])).is_err());
    }
}
