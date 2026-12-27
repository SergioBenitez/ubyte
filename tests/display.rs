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
