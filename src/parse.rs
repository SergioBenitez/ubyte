use crate::ByteUnit;
use crate::decimal::{self, Invalid};

/// Parsing error, as returned by
/// [`ByteUnit::from_str()`](struct.ByteUnit.html#impl-FromStr).
#[non_exhaustive]
#[derive(Debug, Clone)]
pub enum Error {
    /// The input was empty.
    Empty,
    /// Found unexpected character `.1` at byte index `.0`.
    Unexpected(usize, char),
    /// A [`ByteUnit::B`] contained a fractional component.
    FractionalByte,
    /// The parsed byte unit suffix is unknown.
    BadSuffix,
    /// Previous versions returned this error for an oversized whole part.
    /// Such values now saturate at [`ByteUnit::max_value()`].
    BadWhole(core::num::ParseIntError),
    /// The fractional part of the number (`{whole}.{frac}`) was invalid.
    BadFractional(core::num::ParseIntError),
}

impl core::str::FromStr for ByteUnit {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        from_parsed(decimal::parse(s))
    }
}

fn from_parsed(parsed: Result<u64, Invalid>) -> Result<ByteUnit, Error> {
    match parsed {
        Ok(n) => Ok(ByteUnit(n)),
        Err(Invalid::Empty) => Err(Error::Empty),
        Err(Invalid::Unexpected(i, c)) => Err(Error::Unexpected(i, c)),
        Err(Invalid::FractionalByte) => Err(Error::FractionalByte),
        Err(Invalid::BadSuffix) => Err(Error::BadSuffix),
        // A decimal point with no following digits.
        Err(Invalid::BadFractional) => "".parse().map(ByteUnit).map_err(Error::BadFractional),
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use Error::*;
        match self {
            Empty => write!(f, "the input was empty"),
            Unexpected(i, c) => write!(f, "unexpected character {:?} at index `{}`", c, i),
            FractionalByte => write!(f, "unit `B` cannot have a fractional component"),
            BadSuffix => write!(f, "unknown or malformed byte unit suffix"),
            BadWhole(e) => write!(f, "whole part failed to parse: {}", e),
            BadFractional(e) => write!(f, "fractional part failed to parse: {}", e),
        }
    }
}

#[cfg(test)]
mod parse_tests {
    use core::str::FromStr;
    use crate::{ByteUnit, ToByteUnit};

    macro_rules! assert_reject {
        ($($s:expr),* $(,)?) => ($(
            let result = ByteUnit::from_str($s);
            assert!(result.is_err(), "{:?} parsed as {}", $s, result.unwrap());
        )*)
    }

    macro_rules! assert_parses {
        ($($s:expr => $b:expr),* $(,)?) => ($(
            let result = ByteUnit::from_str($s);
            assert!(result.is_ok(), "{:?} failed to parse: {}", $s, result.unwrap_err());
            let actual = result.unwrap();
            assert_eq!(actual, $b, "expected {}, got {}", $b, actual);
        )*)
    }

    #[test]
    fn reject() {
        assert_reject!["", "a", "amb", "1.2", ".", ".23KiB", "1.2.3mb", "1.23bcc"];
        assert_reject!["?mb", "1.2mb.", ".2mb", "99k", "99bk", "1 k b"];
        assert_reject!["1.2mkb", "1kb2", "1MB ", " 1MB"];
        assert_reject!["1.kb", "1.", "1. ", "2. kb"];
    }

    #[test]
    fn unexpected() {
        use super::Error::Unexpected;
        assert!(matches!("".parse::<ByteUnit>(), Err(super::Error::Empty)));
        assert!(matches!("1.2Miβ".parse::<ByteUnit>(), Err(Unexpected(5, 'β'))));
        assert!(matches!("1.2.3".parse::<ByteUnit>(), Err(Unexpected(3, '.'))));
        assert!(matches!(" 1MB".parse::<ByteUnit>(), Err(Unexpected(1, '1'))));
        assert!(matches!("123.45 MiB𝟙".parse::<ByteUnit>(), Err(Unexpected(10, '𝟙'))));
    }

    #[test]
    fn limits() {
        use core::num::IntErrorKind;
        use super::Error::*;

        assert_parses! {
            "18446744073709551615" => ByteUnit::max_value(),
            "18446744073709551616" => ByteUnit::max_value(),
            "18446744073709551616B" => ByteUnit::max_value(),
            "16EiB" => ByteUnit::max_value(),
            "287423890740938348498349344" => ByteUnit::max_value(),
            "18446744073709551616.1 kB" => ByteUnit::max_value(),
            "00000000000000000000001    kIb" => ByteUnit::KiB,
            "18446744073709551615 kB" => ByteUnit::max_value(),
            "18.446744073709551614EB" => ByteUnit::max_value() - 1,
            "18.446744073709551616EB" => ByteUnit::max_value(),
        }

        // An oversized number doesn't excuse a missing digit or a malformed suffix.
        assert!(matches!("18446744073709551616.EB".parse::<ByteUnit>(),
            Err(BadFractional(e)) if *e.kind() == IntErrorKind::Empty));
        assert!(matches!("18446744073709551616.0B".parse::<ByteUnit>(), Err(FractionalByte)));
        assert!(matches!("18446744073709551616   ".parse::<ByteUnit>(), Err(BadSuffix)));
        assert!(matches!("18446744073709551616.β".parse::<ByteUnit>(), Err(Unexpected(21, 'β'))));
        assert!(matches!("1.MB".parse::<ByteUnit>(),
            Err(BadFractional(e)) if *e.kind() == IntErrorKind::Empty));
    }

    #[test]
    fn reject_fractional_bytes() {
        use super::Error::FractionalByte;

        for input in ["0.9", "0.9B", "1.0 b"] {
            assert!(matches!(ByteUnit::from_str(input), Err(FractionalByte)), "{}", input);
        }
    }

    #[test]
    fn fractional() {
        assert_parses! {
            "0.0009kB" => 0.bytes(),
            "0.0015kB" => 1.bytes(),
            "0.9KiB" => 921.bytes(),
            "0.01EiB" => ByteUnit::EiB / 100,
            "1.0021PB" => 1.petabytes() + 2100.gigabytes(),
            "1.07EB" => 1.exabytes() + 70.petabytes(),
            "1.5000000000PiB" => 1.pebibytes() + 512.tibibytes(),
            "0.0000000000000000009EB" => 0.bytes(),
            "0.00000000000000000090EB" => 0.bytes(),
            "0.00000000000000000100EB" => 1.bytes(),
            "0.00000000000000000099EB" => 0.bytes(),
            "0.99999999999999999999KiB" => 1023.bytes(),
            "18.5EB" => ByteUnit::max_value(),
        }
    }

    #[test]
    fn accept() {
        assert_parses! {
            "1" => 1.bytes(),
            "123" => 123.bytes(),
            "99" => 99.bytes(),
            "2394394" => 2394394.bytes(),
            "2874238907409384" => 2874238907409384u64.bytes(),
        }

        assert_parses! {
            "1 b" => 1.bytes(),
            "1 B" => 1.bytes(),
            "1B" => 1.bytes(),
            "1b" => 1.bytes(),
            "1 mb" => 1.megabytes(),
            "1 mib" => 1.mebibytes(),
            "1mib" => 1.mebibytes(),
            "1 kb" => 1.kilobytes(),
            "1 kB" => 1.kilobytes(),
            "1 kib" => 1.kibibytes(),
            "1kib" => 1.kibibytes(),
            "1KiB" => 1.kibibytes(),
            "1GB" => 1.gigabytes(),

            "349 b" => 349.bytes(),
            "13489 mb" => 13489.megabytes(),
            "349b" => 349.bytes(),
            "13489mb" => 13489.megabytes(),
        }

        assert_parses! {
            "0.5KiB" => 512.bytes(),
            "0.5KB" => 500.bytes(),
        }

        assert_parses! {
            "323kB" => 323.kilobytes(),
            "3MB" => 3.megabytes(),
            "3MiB" => 3.mebibytes(),
            "8GiB" => 8.gibibytes(),

            "5MiB" => 3.mebibytes() + 2.mebibytes(),
            "7.06GB" => 7.gigabytes() + 60.megabytes(),
            "7.25GB" => 7.gigabytes() + 250.megabytes(),

            "01MB" => 1.megabytes(),
            "0001MiB" => 1.mebibytes(),
        }

        assert_parses! {
            "9.00000000000000000000MB" => 9.megabytes(),
            "9.000000000000000000000000000000MB" => 9.megabytes(),
        }
    }
}
