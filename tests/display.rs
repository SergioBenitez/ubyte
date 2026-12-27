use ubyte::{ByteUnit, ToByteUnit};

#[test]
fn rounding() {
    assert_eq!(0.bytes().to_string(), "0B");
    assert_eq!(ByteUnit::max_value().to_string(), "16.00EiB");

    // Neighboring byte counts on opposite sides of 1.995 EiB.
    let below = 2_300_078_401_690_659_717u64.bytes();
    assert_eq!(below.to_string(), "1.99EiB");
    assert_eq!((below + 1).to_string(), "2.00EiB");

    // Exact ties, a carry within the fraction and a carry into the whole part.
    assert_eq!(1152.bytes().to_string(), "1.12KiB");
    assert_eq!(1408.bytes().to_string(), "1.38KiB");
    assert_eq!(1015.bytes().to_string(), "1.02kB");
    assert_eq!(1126.bytes().to_string(), "1.10KiB");
    assert_eq!(32767.bytes().to_string(), "32.00KiB");
    assert_eq!(32768.bytes().to_string(), "32KiB");
    assert_eq!(format!("{:04.2}", 32767.bytes()), "0032.00KiB");
}

#[test]
fn zero_precision() {
    assert_eq!(format!("{:.0}", 1536.bytes()), "1KiB");
    assert_eq!(format!("{:.0}", 1537.bytes()), "2KiB");
    assert_eq!(format!("{:.0}", 999990.bytes()), "1MB");

    // Rounding up from 15.5EiB would overflow a u64.
    let half = 15.exbibytes() + 512.pebibytes();
    assert_eq!(format!("{:.0}", half), "15EiB");
    assert_eq!(format!("{:.0}", half + 1), "16EiB");
    assert_eq!(format!("{:.0}", ByteUnit::max_value()), "16EiB");
}

#[test]
fn precision() {
    assert_eq!(format!("{:.18}", ByteUnit::EB + 1), "1.000000000000000001EB");
    assert_eq!(format!("{:.18}", ByteUnit::max_value()), "15.999999999999999999EiB");
    assert_eq!(format!("{:.20}", 1025.bytes()), "1.00097656250000000000KiB");
    assert_eq!(
        format!("{:.61}", ByteUnit::EiB + 1),
        "1.0000000000000000008673617379884035472059622406959533691406250EiB"
    );
}

#[test]
fn petabyte_units() {
    assert_eq!(1.pebibytes().to_string(), "1PiB");
    assert_eq!(1.petabytes().to_string(), "1PB");
    assert_eq!((2.pebibytes() + 512.tibibytes()).to_string(), "2.50PiB");
    assert_eq!(1023.tibibytes().to_string(), "1.12PB");
    assert_eq!(format!("{:.0}", 3.pebibytes() + 1), "3PiB");
}

#[test]
fn exact_units() {
    for &(n, suffix, unit) in &[
        (42, "KiB", ByteUnit::KiB),
        (21, "MiB", ByteUnit::MiB),
        (14, "GiB", ByteUnit::GiB),
        (11, "TiB", ByteUnit::TiB),
        (8, "PiB", ByteUnit::PiB),
        (7, "EiB", ByteUnit::EiB),
    ] {
        let value = unit * n;
        assert_eq!(value.repr(), (n, 0.0, suffix, unit));
        assert_eq!(value.to_string(), format!("{}{}", n, suffix));
    }

    // Prefer the decimal unit when both are exact.
    assert_eq!(125.kibibytes().to_string(), "128kB");
}

#[test]
fn rounded_values() {
    // Compute the entire scaled number in one operation, including the
    // whole part. Up to 19 places, even u64::MAX * 10^p fits in a u128.
    for &value in &[
        1015.bytes(), 1152.bytes(), 1408.bytes(), 32767.bytes(),
        ByteUnit::PB + 1, ByteUnit::PiB - 1, ByteUnit::EiB + 1,
        ByteUnit::max_value(),
    ] {
        let (_, _, suffix, unit) = value.repr();
        let unit = unit.as_u128();
        for p in 1..=19 {
            let scale = 10u128.pow(p as u32);
            let scaled = value.as_u128() * scale;
            let (q, r) = (scaled / unit, scaled % unit);
            let up = 2 * r > unit || (2 * r == unit && q % 2 == 1);
            let rounded = q + up as u128;
            let expected = format!("{}.{:0p$}{}", rounded / scale, rounded % scale, suffix, p = p);
            let actual = format!("{:.*}", p, value);
            assert_eq!(actual, expected);
            assert_eq!(actual.parse::<ByteUnit>().unwrap(), (rounded * unit / scale).bytes());
        }
    }
}

#[test]
fn round_trip() {
    // Every unit divides 10^60. At 59 places even 1EiB + 1 loses a byte.
    let x = ByteUnit::EiB + 1;
    assert_eq!(format!("{:.59}", x).parse::<ByteUnit>().unwrap(), ByteUnit::EiB);

    for &unit in &[
        ByteUnit::B, ByteUnit::kB, ByteUnit::KiB, ByteUnit::MB, ByteUnit::MiB,
        ByteUnit::GB, ByteUnit::GiB, ByteUnit::TB, ByteUnit::TiB,
        ByteUnit::PB, ByteUnit::PiB, ByteUnit::EB, ByteUnit::EiB,
    ] {
        for n in 1..=1000 {
            let x = unit * n;
            for &value in &[x - 1, x, x + 1] {
                assert_eq!(format!("{:.60}", value).parse::<ByteUnit>().unwrap(), value);
            }
        }
    }
}
