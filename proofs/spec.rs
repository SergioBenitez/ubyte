// A string parses if and only if it spells a quantity. Every valid
// decomposition of the string must yield the returned byte count.
verus! {
spec fn parsed(s: Seq<u8>, r: Result<u64, Invalid>) -> bool {
    &&& r.is_ok() == (exists|w, f, t| spelling(s, w, f, t))
    &&& forall|w, f, t| #[trigger] spelling(s, w, f, t) ==>
        r->Ok_0 == byte_count(value(w), f, unit_size(t))
}

// Bytes are integers. Larger units also allow a decimal fraction.
spec fn spelling(s: Seq<u8>, whole: Seq<u8>, frac: Seq<u8>, suffix: Seq<u8>) -> bool {
    &&& digits(whole)
    &&& if frac.len() == 0 {
        s == whole + suffix && unit_size(suffix) > 0
    } else {
        digits(frac) && s == whole + seq![b'.'] + frac + suffix && unit_size(suffix) > 1
    }
}

// Use unbounded integers. Multiply the exact decimal by the unit size,
// round down to a whole byte, and cap the result at the largest ByteUnit.
spec fn byte_count(whole: int, frac: Seq<u8>, size: int) -> int {
    let denominator = scale(frac.len());
    let numerator = whole * denominator + value(frac);
    sat(numerator * size / denominator)
}

spec fn sat(n: int) -> int {
    if n > u64::MAX { u64::MAX as int } else { n }
}

spec fn digits(s: Seq<u8>) -> bool {
    s.len() > 0 && forall|i: int| 0 <= i < s.len() ==> b'0' <= #[trigger] s[i] <= b'9'
}

spec fn scale(n: nat) -> int
    decreases n
{
    if n == 0 { 1 } else { 10 * scale((n - 1) as nat) }
}

spec fn value(ds: Seq<u8>) -> int
    decreases ds.len()
{
    if ds.len() == 0 { 0 }
    else { (ds[0] - b'0') * scale((ds.len() - 1) as nat) + value(ds.drop_first()) }
}

// An omitted unit means bytes. An explicit unit may be preceded by spaces.
// Zero denotes an unknown unit.
#[verifier::opaque]
spec fn unit_size(s: Seq<u8>) -> int {
    let name = unit_name(s);
    if s.len() == 0 || name == seq!['b'] { 1 }
    else if name == seq!['k', 'b'] { pow(1000, 1) }
    else if name == seq!['k', 'i', 'b'] { pow(1024, 1) }
    else if name == seq!['m', 'b'] { pow(1000, 2) }
    else if name == seq!['m', 'i', 'b'] { pow(1024, 2) }
    else if name == seq!['g', 'b'] { pow(1000, 3) }
    else if name == seq!['g', 'i', 'b'] { pow(1024, 3) }
    else if name == seq!['t', 'b'] { pow(1000, 4) }
    else if name == seq!['t', 'i', 'b'] { pow(1024, 4) }
    else if name == seq!['p', 'b'] { pow(1000, 5) }
    else if name == seq!['p', 'i', 'b'] { pow(1024, 5) }
    else if name == seq!['e', 'b'] { pow(1000, 6) }
    else if name == seq!['e', 'i', 'b'] { pow(1024, 6) }
    else { 0 }
}

spec fn unit_name(s: Seq<u8>) -> Seq<char> {
    trim(s).map_values(|c| lower(c))
}

spec fn lower(c: u8) -> char {
    (if b'A' <= c <= b'Z' { (c + 32) as u8 } else { c }) as char
}

spec fn trim(s: Seq<u8>) -> Seq<u8>
    decreases s.len()
{
    if s.len() > 0 && s[0] == b' ' { trim(s.drop_first()) } else { s }
}
}
