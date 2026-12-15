//! Checksum primitives shared by the command line front end.
//!
//! Both algorithms operate on an in-memory byte slice. The caller reads the
//! file once so that the same buffer can feed any requested digest.

/// Polynomial used by the CRC-32 variant defined in IEEE 802.3, bit reversed.
const CRC32_POLY: u32 = 0xedb8_8320;

/// Largest prime below 2^16, required by the Adler-32 modulus.
const ADLER_MOD: u32 = 65_521;

/// Compute the CRC-32 checksum of a byte slice.
///
/// The loop mirrors the reference implementation: initialise the register with
/// all ones, shift bit by bit, then invert the register before returning.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (CRC32_POLY & mask);
        }
    }
    !crc
}

/// Compute the Adler-32 checksum of a byte slice.
///
/// `a` accumulates the byte sum and `b` accumulates the running `a` values;
/// both are reduced modulo 65521 after every byte.
pub fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for byte in data {
        a = (a + u32::from(*byte)) % ADLER_MOD;
        b = (b + a) % ADLER_MOD;
    }
    (b << 16) | a
}

/// Render a checksum as eight lowercase hexadecimal digits.
pub fn to_hex(value: u32) -> String {
    format!("{value:08x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_check_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn crc32_of_empty_input_is_zero() {
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn crc32_notices_a_single_byte_edit() {
        assert_ne!(crc32(b"archive.log"), crc32(b"archive.loG"));
    }

    #[test]
    fn adler32_matches_check_vector() {
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn adler32_of_empty_input_is_one() {
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn hex_is_zero_padded() {
        assert_eq!(to_hex(0x1f), "0000001f");
        assert_eq!(to_hex(0xffff_ffff), "ffffffff");
    }
}
