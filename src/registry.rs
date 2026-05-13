//! Name to implementation table for the supported checksum algorithms.
//!
//! The table is built once behind a `OnceLock` and then queried by name, which
//! keeps the CLI free of match arms when a new digest is registered.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::checksums::{adler32, crc32};

/// Algorithm applied when the caller does not pass `--algo`.
pub const DEFAULT_ALGO: &str = "crc32";

/// Signature shared by every digest function.
pub type Digest = fn(&[u8]) -> u32;

/// Static description of one supported algorithm.
pub struct AlgoSpec {
    pub name: &'static str,
    pub digest: Digest,
    pub polynomial: &'static str,
    pub reference: &'static str,
}

fn table() -> &'static HashMap<&'static str, AlgoSpec> {
    static TABLE: OnceLock<HashMap<&'static str, AlgoSpec>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut map = HashMap::new();
        map.insert(
            "crc32",
            AlgoSpec {
                name: "crc32",
                digest: crc32,
                polynomial: "0xedb88320",
                reference: "IEEE 802.3",
            },
        );
        map.insert(
            "adler32",
            AlgoSpec {
                name: "adler32",
                digest: adler32,
                polynomial: "mod 65521",
                reference: "RFC 1950",
            },
        );
        map
    })
}

/// Look up an algorithm by its lower case CLI name.
pub fn lookup(name: &str) -> Option<&'static AlgoSpec> {
    table().get(name)
}

/// Every registered algorithm, sorted by name.
pub fn names() -> Vec<&'static AlgoSpec> {
    let mut specs: Vec<&'static AlgoSpec> = table().values().collect();
    specs.sort_by_key(|spec| spec.name);
    specs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_algorithm_is_registered() {
        assert!(lookup(DEFAULT_ALGO).is_some());
    }

    #[test]
    fn unknown_names_are_rejected() {
        assert!(lookup("sha256").is_none());
    }

    #[test]
    fn names_are_sorted() {
        let listed: Vec<&str> = names().iter().map(|spec| spec.name).collect();
        assert_eq!(listed, vec!["adler32", "crc32"]);
    }
}
