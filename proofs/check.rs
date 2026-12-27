// Use the library sources directly so verification adds no crate dependencies.
#![allow(deprecated, unexpected_cfgs)]

#[path = "../src/arithmetic.rs"] mod arithmetic;
#[path = "../src/decimal.rs"] mod decimal;
pub use byte_unit::{ByteUnit, ToByteUnit};

mod parse {
    include!("../src/parse.rs");

    // Verus proves decimal::parse for every &str. Check the second half of
    // FromStr for every possible result.
    #[kani::proof]
    fn public_result() {
        use core::num::IntErrorKind;
        let n: u64 = kani::any();
        let i: usize = kani::any();
        let c: char = kani::any();
        assert_eq!(from_parsed(Ok(n)).unwrap().as_u64(), n);
        assert!(matches!(from_parsed(Err(Invalid::Empty)), Err(Error::Empty)));
        assert!(matches!(from_parsed(Err(Invalid::Unexpected(i, c))),
            Err(Error::Unexpected(j, d)) if i == j && c == d));
        assert!(matches!(from_parsed(Err(Invalid::BadSuffix)), Err(Error::BadSuffix)));
        assert!(matches!(from_parsed(Err(Invalid::FractionalByte)), Err(Error::FractionalByte)));
        assert!(matches!(from_parsed(Err(Invalid::BadFractional)),
            Err(Error::BadFractional(e)) if *e.kind() == IntErrorKind::Empty));
    }
}

mod byte_unit {
    include!("../src/byte_unit.rs");

    #[kani::proof]
    #[kani::unwind(6)]
    fn parts() {
        let n: u64 = kani::any();
        let (whole, rem, suffix, unit) = ByteUnit(n).parts();
        assert!(unit.0 > 0 && unit.0 <= 1 << 60);
        assert!(whole < 1000);
        assert!(n == 0 || whole > 0);
        assert!(rem < unit.0);

        macro_rules! check {
            ($si:ident, $iec:ident, $power:literal) => {{
                const SI: u64 = 1000u64.pow($power);
                const IEC: u64 = 1024u64.pow($power);
                if n >= SI {
                    // Prefer exact units, breaking ties in favor of SI.
                    let expected = if n % SI == 0 {
                        SI
                    } else if n % IEC == 0 || n % SI >= IEC - SI {
                        IEC
                    } else {
                        SI
                    };

                    assert_eq!(unit.0, expected);
                    if expected == SI {
                        assert_eq!((whole, rem, suffix), (n / SI, n % SI, stringify!($si)));
                    } else {
                        assert_eq!((whole, rem, suffix), (n / IEC, n % IEC, stringify!($iec)));
                    }
                    return;
                }
            }};
        }

        check!(EB, EiB, 6);
        check!(PB, PiB, 5);
        check!(TB, TiB, 4);
        check!(GB, GiB, 3);
        check!(MB, MiB, 2);
        check!(kB, KiB, 1);
        assert_eq!((whole, rem, suffix, unit.0), (n, 0, "B", 1));
    }

    #[kani::proof]
    #[kani::unwind(5)]
    fn zero_precision() {
        let n = ByteUnit(kani::any());
        let (whole, rem, suffix, unit) = n.parts();
        let result = n.rounded();
        if 2 * rem <= unit.0 {
            assert_eq!(result, (whole, suffix));
        } else if let Some(bytes) = (whole + 1).checked_mul(unit.0) {
            let (w, _, s, _) = ByteUnit(bytes).parts();
            assert_eq!(result, (w, s));
        } else {
            assert_eq!(result, (16, "EiB"));
        }
    }
}

#[kani::proof]
fn saturation() {
    let (whole, unit, frac): (u64, u64, u64) = kani::any();
    let result = whole * ByteUnit(unit) + frac;
    let exact = (whole as u128) * (unit as u128) + (frac as u128);
    assert_eq!(result.as_u128(), exact.min(u64::MAX as u128));
}

#[kani::proof]
fn integers() {
    let i: i128 = kani::any();
    let u: u128 = kani::any();
    assert_eq!(i.bytes().as_u64(), i.clamp(0, u64::MAX as i128) as u64);
    assert_eq!(u.bytes().as_u64(), u.min(u64::MAX as u128) as u64);
}

#[kani::proof]
fn shifts() {
    let n: u64 = kani::any();
    let k: u64 = kani::any();
    let left = (n.bytes() << k).as_u64();
    let right = (n.bytes() >> k).as_u64();
    if k < 64 {
        let wide = (n as u128) << k;
        assert_eq!(left, wide.min(u64::MAX as u128) as u64);
        assert_eq!(right, n >> k);
    } else {
        assert_eq!(left, if n == 0 { 0 } else { u64::MAX });
        assert_eq!(right, 0);
    }
}
