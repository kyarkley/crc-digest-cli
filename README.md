# crc-digest-cli

A small Rust command line tool that reports CRC-32 and Adler-32 digests for
files, written for checking log archives before and after transfer.

## Quick start

Build the binary and run it against a sample archive:

    cargo build --release
    ./target/release/crc archive.log.gz

Output is one line per invocation, in the layout of `cksum`:

```
1c291ca3  archive.log.gz
```

Switch digest and ask for structured output:

    ./target/release/crc archive.log.gz --algo adler32 --json

```
{"file":"archive.log.gz","algo":"adler32","checksum":"2a5f0b71","bytes":1048576}
```

## How it works

Both digests are implemented from their specifications, without external crates:

- `crc32` follows IEEE 802.3: the register starts at `0xffffffff`, each byte
  is shifted through the reversed polynomial `0xedb88320`, and the register
  is inverted before it is printed.
- `adler32` follows RFC 1950: two sums are accumulated modulo 65521, the high
  half holding the running total.
- Algorithms live in a `HashMap` keyed by CLI name, so `--list` and `--algo`
  read from one table.

The file is read into memory once and the same buffer feeds whichever digest
was requested.

## Options

| Flag | Meaning |
| --- | --- |
| `--algo <name>` | digest to apply, `crc32` (default) or `adler32` |
| `--json` | print a single JSON object instead of a plain line |
| `--list` | print registered algorithms with their reference and exit |
| `-h`, `--help` | print usage and exit |

Exit codes: `0` when a checksum is printed, `1` when the file cannot be read
or the algorithm is unknown, `2` when the command line cannot be parsed.

## Layout

```
src/main.rs        argument parsing and output
src/checksums.rs   CRC-32 and Adler-32 implementations
src/registry.rs    name to implementation table
```

## Tests

    cargo test

The suite covers the published check vectors (`123456789` for CRC-32,
`Wikipedia` for Adler-32), empty input, hex padding, and argument errors.

Source: https://github.com/kyarkley/crc-digest-cli
