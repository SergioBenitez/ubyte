#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &str| {
    if let Ok(value) = data.parse::<ubyte::ByteUnit>() {
        assert_eq!(format!("{:.60}", value).parse::<ubyte::ByteUnit>().unwrap(), value);
    }
});
