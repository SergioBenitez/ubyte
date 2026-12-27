# ubyte &thinsp; [![crates.io]][crate] [![docs.rs]][docs]

[crates.io]: https://img.shields.io/crates/v/ubyte.svg
[crate]: https://crates.io/crates/ubyte
[docs.rs]: https://docs.rs/ubyte/badge.svg
[docs]: https://docs.rs/ubyte

A simple, human-friendly, `#![no_std]` Rust library for byte units with
`const` constructors and saturating arithmetic.

```rust
use ubyte::{ByteUnit, ToByteUnit};

// Constructors and associated constants for SI and IEC units up to EB and EiB.
let half_mb = 500.kilobytes();
let half_mb = ByteUnit::Kilobyte(500);
let half_mb = 500 * ByteUnit::kB;

// Arithmetic and integer conversions saturate.
let exbibyte_too_large_a = 1024 * ByteUnit::EiB;
let exbibyte_too_large_b = ByteUnit::Exbibyte(1024);
let exbibyte_too_large_c = 1024.exbibytes();
assert_eq!(exbibyte_too_large_a, ByteUnit::max_value());
assert_eq!(exbibyte_too_large_b, ByteUnit::max_value());
assert_eq!(exbibyte_too_large_c, ByteUnit::max_value());

// Printing is human-friendly and customizable.
assert_eq!(323.kilobytes().to_string(), "323kB");
assert_eq!(3.mebibytes().to_string(), "3MiB");
assert_eq!((7.gigabytes() + 58.mebibytes() + 3.kilobytes()).to_string(), "7.06GB");
assert_eq!(format!("{:.0}", 7.gibibytes() + 920.mebibytes()), "8GiB");
assert_eq!(format!("{:.3}", 7.gibibytes() + 920.mebibytes()), "7.898GiB");
assert_eq!(format!("{:04.2}", 999.kilobytes() + 990.bytes()), "0976.55KiB");
assert_eq!(format!("{:02.0}", 999.kilobytes() + 990.bytes()), "01MB");

// Parsing is intuitive.
assert_eq!("10 KiB".parse::<ByteUnit>().unwrap(), 10.kibibytes());
assert_eq!("10kb".parse::<ByteUnit>().unwrap(), 10.kilobytes());
assert_eq!("512Kb".parse::<ByteUnit>().unwrap(), 512.kilobytes());
assert_eq!("0.2MB".parse::<ByteUnit>().unwrap(), 200.kilobytes());
assert_eq!("1.5 MiB".parse::<ByteUnit>().unwrap(), 1.mebibytes() + 512.kibibytes());
assert_eq!("7.25 gb".parse::<ByteUnit>().unwrap(), 7.gigabytes() + 250.megabytes());

// Write bytes as integers. 0.0015kB is 1.5 bytes, rounded down to 1.
assert!("1.5B".parse::<ByteUnit>().is_err());
assert_eq!("0.0015kB".parse::<ByteUnit>().unwrap(), 1.bytes());

// 16EiB is one byte more than a ByteUnit can hold.
assert_eq!("16EiB".parse::<ByteUnit>().unwrap(), ByteUnit::max_value());
```

See the [documentation](http://docs.rs/ubyte) for detailed usage information.

# Usage

Add the following to your `Cargo.toml`:

```toml
[dependencies]
ubyte = "0.10"
```

For `serde` (de)serialization support, enable the `serde` feature, which is
disabled by default:

```toml
[dependencies]
ubyte = { version = "0.10", features = ["serde"] }
```

# Verification

We prove that `ByteUnit::from_str()` never panics and accepts exactly the
strings in the [specification](proofs/spec.rs), regardless of length.
For every valid input, the result is the exact number of bytes rounded
down and capped at `ByteUnit::max_value()`.

We also verify unit selection and rounding for display and prove that
60 decimal places suffice to represent any `ByteUnit` exactly.

`./proofs/verify` runs the tests and checks the proofs. You'll need Python 3,
Cargo, Verus, and Kani. See [CI](.github/workflows/verify.yml) for versions.

# License

`ubyte` is licensed under either of the following, at your option:

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT License ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in `ubyte` by you shall be dual licensed as above without any
additional terms or conditions.
