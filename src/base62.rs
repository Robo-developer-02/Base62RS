//! base62
//!
//! Rust port of the original Python implementation.
//! Functionality is preserved.

use std::fmt;

use num_bigint::BigUint;
use num_traits::{ToPrimitive, Zero};

pub const BASE: u32 = 62;

pub const CHARSET_DEFAULT: &str =
    "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

pub const CHARSET_INVERTED: &str =
    "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

#[derive(Debug, Clone)]
pub enum Base62Error {
    InvalidCharacter(char),
    InvalidType(&'static str),
    EmptyEncodedString,
}

impl fmt::Display for Base62Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Base62Error::InvalidCharacter(c) => {
                write!(f, "base62: Invalid character ({})", c)
            }
            Base62Error::InvalidType(msg) => write!(f, "{msg}"),
            Base62Error::EmptyEncodedString => write!(f, "Encoded string is empty"),
        }
    }
}

impl std::error::Error for Base62Error {}

/// Encodes a given integer `n`.
pub fn encode(mut n: u128, charset: &str) -> String {
    let chars: Vec<char> = charset.chars().collect();

    if n == 0 {
        return "0".to_string();
    }

    let mut out = Vec::new();

    while n > 0 {
        let r = (n % BASE as u128) as usize;
        out.push(chars[r]);
        n /= BASE as u128;
    }

    out.iter().rev().collect()
}

/// Convenience wrapper using the default charset.
pub fn encode_default(n: u128) -> String {
    encode(n, CHARSET_DEFAULT)
}

/// Encodes an arbitrary-precision integer (BigUint). Needed because byte
/// strings longer than 16 bytes don't fit in a u128.
fn encode_biguint(mut n: BigUint, charset: &str) -> String {
    let chars: Vec<char> = charset.chars().collect();
    let base = BigUint::from(BASE);

    if n.is_zero() {
        return "0".to_string();
    }

    let mut out = Vec::new();

    while !n.is_zero() {
        let r = (&n % &base).to_usize().unwrap();
        out.push(chars[r]);
        n /= &base;
    }

    out.iter().rev().collect()
}

/// Encodes a byte slice into a base62 string.
///
/// Uses BigUint internally (not u128) so inputs longer than 16 bytes are
/// encoded correctly, matching the Python implementation's arbitrary
/// precision integers.
pub fn encode_bytes(bytes: &[u8], charset: &str) -> String {
    let chars: Vec<char> = charset.chars().collect();

    // Count leading zeros.
    let leading_zeros_count = bytes.iter().take_while(|&&b| b == 0).count();

    // Encode leading zeros exactly like Python version.
    let (n, r) = (
        leading_zeros_count / (chars.len() - 1),
        leading_zeros_count % (chars.len() - 1),
    );

    let mut zero_padding = String::new();

    for _ in 0..n {
        zero_padding.push('0');
        zero_padding.push(*chars.last().unwrap());
    }

    if r != 0 {
        zero_padding.push('0');
        zero_padding.push(chars[r]);
    }

    // Special case: empty input or all zeros.
    if leading_zeros_count == bytes.len() {
        return zero_padding;
    }

    // Convert remaining (non-leading-zero) bytes to an arbitrary-precision
    // integer — this is the part that overflowed u128 for inputs > 16 bytes.
    let value = BigUint::from_bytes_be(&bytes[leading_zeros_count..]);

    let encoded = encode_biguint(value, charset);
    format!("{zero_padding}{encoded}")
}

/// Convenience wrapper using default charset.
pub fn encode_bytes_default(bytes: &[u8]) -> String {
    encode_bytes(bytes, CHARSET_DEFAULT)
}

/// Decodes a base62 encoded string into an integer.
pub fn decode(encoded: &str, charset: &str) -> Result<u128, Base62Error> {
    let mut value: u128 = 0;

    for ch in encoded.chars() {
        let digit = value_of(ch, charset)? as u128;
        value = value * BASE as u128 + digit;
    }

    Ok(value)
}

/// Convenience wrapper.
pub fn decode_default(encoded: &str) -> Result<u128, Base62Error> {
    decode(encoded, CHARSET_DEFAULT)
}

/// Decodes a base62 string into an arbitrary-precision integer (BigUint).
fn decode_biguint(encoded: &str, charset: &str) -> Result<BigUint, Base62Error> {
    let mut value = BigUint::zero();
    let base = BigUint::from(BASE);

    for ch in encoded.chars() {
        let digit = value_of(ch, charset)?;
        value = value * &base + BigUint::from(digit);
    }

    Ok(value)
}

/// Decodes a base62 string into bytes.
///
/// Uses BigUint internally (not u128) so encoded strings representing more
/// than 16 bytes of original data are decoded correctly.
pub fn decode_bytes(encoded: &str, charset: &str) -> Result<Vec<u8>, Base62Error> {
    let chars: Vec<char> = encoded.chars().collect();

    let mut index = 0usize;
    let mut leading_null_bytes = Vec::new();

    while index + 1 < chars.len() && chars[index] == '0' {
        let count = value_of(chars[index + 1], charset)?;
        leading_null_bytes.extend(std::iter::repeat(0u8).take(count));
        index += 2;
    }

    let remaining: String = chars[index..].iter().collect();

    if remaining.is_empty() {
        return Ok(leading_null_bytes);
    }

    let decoded = decode_biguint(&remaining, charset)?;

    // BigUint::to_bytes_be() returns [0] for a zero value and otherwise
    // drops leading zero bytes on its own — but a decoded value of 0 here
    // means the "remaining" part encoded no extra bytes, so we want an
    // empty buffer, not a stray [0] byte.
    let buf = if decoded.is_zero() {
        Vec::new()
    } else {
        decoded.to_bytes_be()
    };

    leading_null_bytes.extend(buf);

    Ok(leading_null_bytes)
}

/// Convenience wrapper.
pub fn decode_bytes_default(encoded: &str) -> Result<Vec<u8>, Base62Error> {
    decode_bytes(encoded, CHARSET_DEFAULT)
}

/// Returns the numeric value of a base62 character.
fn value_of(ch: char, charset: &str) -> Result<usize, Base62Error> {
    charset
        .chars()
        .position(|c| c == ch)
        .ok_or(Base62Error::InvalidCharacter(ch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_const() {
        assert_eq!(CHARSET_DEFAULT.len(), BASE as usize);
        assert_eq!(CHARSET_INVERTED.len(), BASE as usize);
    }

    #[test]
    fn test_basic() {
        assert_eq!(encode_default(0), "0");
        assert_eq!(decode_default("0").unwrap(), 0);
        assert_eq!(decode_default("0000").unwrap(), 0);
        assert_eq!(decode_default("000001").unwrap(), 1);

        assert_eq!(encode_default(34441886726), "base62");
        assert_eq!(decode_default("base62").unwrap(), 34441886726);
    }

    #[test]
    fn test_basic_inverted() {
        assert_eq!(encode(0, CHARSET_INVERTED), "0");
        assert_eq!(decode("0", CHARSET_INVERTED).unwrap(), 0);
        assert_eq!(decode("0000", CHARSET_INVERTED).unwrap(), 0);
        assert_eq!(decode("000001", CHARSET_INVERTED).unwrap(), 1);

        assert_eq!(encode(10231951886, CHARSET_INVERTED), "base62");
        assert_eq!(
            decode("base62", CHARSET_INVERTED).unwrap(),
            10231951886
        );
    }

    #[test]
    fn test_bytes_to_int() {
        let pairs = [
            (vec![0x01], 1u128),
            (vec![0x01, 0x01], 0x0101),
            (vec![0xff, 0xff], 0xffff),
            (vec![0x01, 0x01, 0x01], 0x010101),
            (vec![1, 2, 3, 4, 5, 6, 7, 8], 0x0102030405060708u128),
        ];

        for (bytes, expected) in pairs {
            let mut value = 0u128;
            for b in bytes {
                value = (value << 8) | b as u128;
            }
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn test_encodebytes() {
        let pairs = [
            (vec![0x01], 1u128),
            (vec![0x01, 0x01], 0x0101),
            (vec![0xff, 0xff], 0xffff),
            (vec![0x01, 0x01, 0x01], 0x010101),
            (vec![1, 2, 3, 4, 5, 6, 7, 8], 0x0102030405060708u128),
        ];

        for (bytes, value) in pairs {
            assert_eq!(encode_bytes_default(&bytes), encode_default(value));
        }
    }

    #[test]
    fn test_decodebytes() {
        for s in ["0", "1", "a", "z", "ykzvd7ga"] {
            let decoded = decode_bytes_default(s).unwrap();

            let mut value = 0u128;
            for b in decoded {
                value = (value << 8) | b as u128;
            }

            assert_eq!(value, decode_default(s).unwrap());
        }
    }

    #[test]
    fn test_roundtrip() {
        let inputs = [
            vec![],
            b"0".to_vec(),
            b"bytes to encode".to_vec(),
            vec![0x01, 0x00, 0x80],
        ];

        for input in inputs {
            let encoded = encode_bytes_default(&input);
            let output = decode_bytes_default(&encoded).unwrap();
            assert_eq!(input, output);
        }
    }

    #[test]
    fn test_invalid_alphabet() {
        assert!(decode_default("+").is_err());
    }

    #[test]
    fn test_leading_zeros() {
        let cases = [
            (vec![], ""),
            (vec![0], "01"),
            (vec![0, 0], "02"),
            (vec![0, 1], "011"),
            (vec![0; 61], "0z"),
            ({
                let v = vec![0; 62];
                v
            }, "0z01"),
        ];

        for (input, expected) in cases {
            let encoded = encode_bytes_default(&input);
            assert_eq!(encoded, expected);

            let decoded = decode_bytes_default(&encoded).unwrap();
            assert_eq!(decoded, input);
        }
    }

    // This is the case that failed before the BigUint fix: > 16 bytes.
    #[test]
    fn test_large_input_over_u128() {
        let input: Vec<u8> = (0..40u8).collect(); // 40 bytes, way over 16
        let encoded = encode_bytes_default(&input);
        let decoded = decode_bytes_default(&encoded).unwrap();
        assert_eq!(input, decoded);
    }
}