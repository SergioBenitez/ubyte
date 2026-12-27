// The public BadFractional error also carries a ParseIntError.
pub(crate) enum Invalid {
    Empty,
    Unexpected(usize, char),
    FractionalByte,
    BadSuffix,
    BadFractional,
}

pub(crate) fn parse(s: &str) -> Result<u64, Invalid> {
    let (whole, frac, suffix) = match split(s) {
        Ok(parts) => parts,
        Err(i) => {
            let tail = s.split_at(i).1;
            return match tail.chars().next() {
                Some(c) => Err(Invalid::Unexpected(i, c)),
                None => Err(Invalid::Empty),
            };
        }
    };

    let unit = parse_suffix(suffix.as_bytes()).ok_or(Invalid::BadSuffix)?;
    if unit == 1 && frac.is_some() {
        return Err(Invalid::FractionalByte);
    }

    let n = integer(whole.as_bytes()).unwrap_or(u64::MAX);
    let rem = match frac {
        None => 0,
        Some(f) => {
            let digits = f.as_bytes();
            if digits.is_empty() {
                return Err(Invalid::BadFractional);
            }

            fraction(digits, unit)
        }
    };

    Ok(n.saturating_mul(unit).saturating_add(rem))
}

fn integer(digits: &[u8]) -> Option<u64> {
    let mut n = 0u64;
    let mut i = 0;
    while i < digits.len() {
        let d = u64::from(digits[i] - b'0');
        n = n.checked_mul(10)?.checked_add(d)?;
        i += 1;
    }

    Some(n)
}

// An omitted suffix means bytes. Spaces are only allowed before a unit.
fn parse_suffix(s: &[u8]) -> Option<u64> {
    if s.is_empty() {
        return Some(1);
    }

    let mut start = 0;
    while start < s.len() && s[start] == b' ' {
        start += 1;
    }

    let len = s.len() - start;
    if len == 0 || !s[s.len() - 1].eq_ignore_ascii_case(&b'b') {
        return None;
    }

    let base: u64 = match len {
        1 => return Some(1),
        2 => 1000,
        3 if s[start + 1].eq_ignore_ascii_case(&b'i') => 1024,
        _ => return None,
    };

    let square = base * base;
    let cube = square * base;
    match s[start].to_ascii_lowercase() {
        b'k' => Some(base),
        b'm' => Some(square),
        b'g' => Some(cube),
        b't' => Some(square * square),
        b'p' => Some(square * cube),
        b'e' => Some(cube * cube),
        _ => None,
    }
}

// Split the number at the decimal point and at the start of the suffix.
// Only ASCII is accepted, so the byte offsets are also character boundaries.
fn split(s: &str) -> Result<(&str, Option<&str>, &str), usize> {
    let bytes = s.as_bytes();
    let mut whole = 0;
    while whole < bytes.len() && bytes[whole].is_ascii_digit() {
        whole += 1;
    }

    let mut end = whole;
    if end < bytes.len() && bytes[end] == b'.' {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
    }

    let mut i = end;
    while i < bytes.len() {
        match bytes[i].to_ascii_lowercase() {
            b'b' | b'e' | b'g' | b'i' | b'k' | b'm' | b'p' | b't' | b' ' => i += 1,
            _ => return Err(i),
        }
    }

    if whole == 0 {
        return Err(0);
    }

    let (number, suffix) = s.split_at(end);
    let (whole, frac) = number.split_at(whole);
    let frac = if frac.is_empty() { None } else { Some(frac.split_at(1).1) };
    Ok((whole, frac, suffix))
}

// Prepending d to .xyz gives (d + .xyz) / 10. In bytes we can discard
// the sub-byte remainder at each step. The numerator is less than
// 10 * unit <= 10 * 2^60, which fits in a u64.
fn fraction(digits: &[u8], unit: u64) -> u64 {
    let mut bytes = 0;
    let mut i = digits.len();
    while i > 0 {
        i -= 1;
        bytes = (u64::from(digits[i] - b'0') * unit + bytes) / 10;
    }

    bytes
}

// Write the fractional digits into a zero-filled buffer. Return true
// if rounding carries into the whole part.
pub(crate) fn write_fraction(remainder: u64, unit: u64, digits: &mut [u8]) -> bool {
    let mut rem = remainder;
    let mut i = 0;
    while i < digits.len() && rem != 0 {
        rem *= 10;
        digits[i] += (rem / unit) as u8;
        rem %= unit;
        i += 1;
    }

    // Round to nearest, breaking ties towards the even digit.
    let odd = digits[digits.len() - 1] % 2 == 1;
    if 2 * rem > unit || (2 * rem == unit && odd) {
        return increment(digits);
    }

    false
}

fn increment(digits: &mut [u8]) -> bool {
    let mut i = digits.len();
    while i != 0 {
        i -= 1;
        if digits[i] != b'9' {
            digits[i] += 1;
            return false;
        }

        digits[i] = b'0';
    }

    true
}
