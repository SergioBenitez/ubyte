#![feature(proc_macro_hygiene)]
#![verifier::loop_isolation(false)]
use vstd::prelude::*;
use vstd::string::StringSliceAdditionalSpecFns;
use vstd::utf8::*;
use vstd::arithmetic::div_mod::*;
use vstd::arithmetic::power::pow;

verus! {
spec fn all_digits(s: Seq<u8>, a: int, b: int) -> bool {
    forall|i: int| a <= i < b ==> b'0' <= #[trigger] s[i] <= b'9'
}

spec fn ascii(s: Seq<u8>, n: int) -> bool {
    forall|i: int| 0 <= i < n ==> #[trigger] s[i] <= 127
}

proof fn boundary(s: Seq<u8>, i: int)
    requires valid_utf8(s), 0 <= i <= s.len(), ascii(s, i),
    ensures is_char_boundary(s, i),
    decreases i,
{
    if i > 0 {
        assert(s[0] <= 127);
        assert(length_of_first_scalar(s) == 1);
        boundary(pop_first_scalar(s), i - 1);
    }
}

spec fn suffix_byte(c: u8) -> bool {
    matches!(lower(c), 'b' | 'e' | 'g' | 'i' | 'k' | 'm' | 'p' | 't' | ' ')
}

// The scanner checks the order of digits, decimal point and suffix characters.
spec fn lexical(s: Seq<u8>) -> bool {
    &&& s.len() > 0
    &&& b'0' <= s[0] <= b'9'
    &&& prefix(s, s.len() as int)
}

spec fn prefix(s: Seq<u8>, n: int) -> bool {
    &&& forall|i: int| 0 <= i < n ==>
        b'0' <= #[trigger] s[i] <= b'9' || s[i] == b'.' || suffix_byte(s[i])
    &&& forall|i: int, j: int| 0 <= i < j < n ==>
        (#[trigger] s[i] == b'.' ==> #[trigger] s[j] != b'.') &&
        (suffix_byte(s[i]) ==> suffix_byte(s[j]))
}

// Syntax errors take precedence over a missing initial digit.
spec fn unexpected(s: Seq<u8>, i: int) -> bool {
    &&& 0 <= i < s.len()
    &&& is_char_boundary(s, i)
    &&& if prefix(s, s.len() as int) {
        i == 0 && !(b'0' <= s[0] <= b'9')
    } else {
        prefix(s, i) && !prefix(s, i + 1)
    }
}

spec fn middle(f: Option<&str>) -> Seq<u8> {
    match f {
        Some(frac) => seq![b'.'] + frac.spec_bytes(),
        None => Seq::empty(),
    }
}

spec fn pieces(s: Seq<u8>, w: Seq<u8>, mid: Seq<u8>, t: Seq<u8>) -> bool {
    &&& s == w + mid + t
    &&& digits(w)
    &&& mid.len() == 0 || (mid[0] == b'.' && all_digits(mid, 1, mid.len() as int))
    &&& forall|j: int| 0 <= j < t.len() ==> suffix_byte(#[trigger] t[j])
}

// The integer q is exactly the floor of the fraction of u bytes.
spec fn exact(ds: Seq<u8>, u: int, q: int) -> bool {
    &&& q * scale(ds.len()) <= value(ds) * u
    &&& value(ds) * u < (q + 1) * scale(ds.len())
}

proof fn prepend(ds: Seq<u8>, u: int, q: int)
    requires ds.len() > 0, exact(ds.drop_first(), u, q),
    ensures exact(ds, u, ((ds[0] - b'0') * u + q) / 10),
{
    let t = ds.drop_first();
    let m = scale(t.len());
    let d = ds[0] - b'0';
    let n = (d * u + q) / 10;
    assert(n * (10 * m) <= (d * m + value(t)) * u < (n + 1) * (10 * m))
        by(nonlinear_arith)
        requires 10 * n <= d * u + q < 10 * (n + 1),
                 q * m <= value(t) * u < (q + 1) * m;
}

proof fn zero(ds: Seq<u8>)
    requires forall|i: int| 0 <= i < ds.len() ==> #[trigger] ds[i] == b'0',
    ensures value(ds) == 0,
    decreases ds.len(),
{
    if ds.len() > 0 {
        zero(ds.drop_first());
        assert(ds[0] == b'0');
    }
}

// The weight of a digit depends only on the number of places to its right.
proof fn write_at(ds: Seq<u8>, i: int, b: u8)
    requires 0 <= i < ds.len(),
    ensures value(ds.update(i, b)) == value(ds)
        + (b - ds[i]) * scale((ds.len() - i - 1) as nat),
    decreases ds.len(),
{
    if i == 0 {
        assert(ds.update(i, b).drop_first() =~= ds.drop_first());
        assert((b - b'0') * scale((ds.len() - 1) as nat)
            == (ds[0] - b'0') * scale((ds.len() - 1) as nat)
             + (b - ds[0]) * scale((ds.len() - 1) as nat)) by(nonlinear_arith);
    } else {
        write_at(ds.drop_first(), i - 1, b);
        assert(ds.update(i, b).drop_first() =~= ds.drop_first().update(i - 1, b));
    }
}

proof fn parity(ds: Seq<u8>)
    requires ds.len() > 0,
    ensures value(ds) % 2 == ds.last() % 2,
    decreases ds.len(),
{
    if ds.len() > 1 {
        parity(ds.drop_first());
        let n = (ds.len() - 1) as nat;
        assert((ds[0] - b'0') * scale(n) == 2 * (5 * (ds[0] - b'0') * scale((n - 1) as nat)))
            by(nonlinear_arith) requires scale(n) == 10 * scale((n - 1) as nat);
    } else {
        reveal_with_fuel(value, 2);
    }
}

spec fn rounded(x: int, u: int) -> int {
    let q = x / u;
    let r = x % u;
    if 2 * r < u || (2 * r == u && q % 2 == 0) { q } else { q + 1 }
}

// One more digit, with m places of weight to its right.
proof fn advance(v: int, m: int, r: int, u: int)
    requires 0 < u
    ensures (v + (10 * r / u) * m) * u + (10 * r % u) * m == v * u + r * (10 * m)
{
    lemma_fundamental_div_mod(10 * r, u);
    let q = 10 * r / u;
    let t = 10 * r % u;
    assert((v + q * m) * u + t * m == v * u + r * (10 * m))
        by(nonlinear_arith) requires 10 * r == u * q + t;
}

proof fn precise(r: int, u: int)
    requires 0 <= r < u, scale(60) > 0, scale(60) % u == 0,
    ensures rounded(r * scale(60), u) * u == r * scale(60),
            rounded(r * scale(60), u) < scale(60),
{
    let s = scale(60);
    let k = s / u;
    lemma_fundamental_div_mod(s, u);
    assert(r * s == (r * k) * u) by(nonlinear_arith) requires s == u * k;
    lemma_fundamental_div_mod_converse(r * s, u, r * k, 0);
    assert(r * k < s) by(nonlinear_arith)
        requires 0 < s, s == u * k, 0 <= r < u;
}

proof fn nonnegative(ds: Seq<u8>)
    requires all_digits(ds, 0, ds.len() as int),
    ensures 0 <= value(ds), scale(ds.len()) > 0,
    decreases ds.len(),
{
    if ds.len() > 0 {
        let t = ds.drop_first();
        nonnegative(t);
        assert(0 <= (ds[0] - b'0') * scale(t.len())) by(nonlinear_arith)
            requires ds[0] >= b'0', scale(t.len()) > 0;
    }
}
}

// Run the production digit writer and reader on the same buffer.
#[verus_spec(result =>
    requires unit > 0, exists|s| unit_size(s) == unit,
    ensures result == n,
)]
fn round_trip(n: u64, unit: u64) -> u64 {
    proof! {
        let s = choose|s| unit_size(s) == unit;
        unit_properties(s);
    }
    let whole = n / unit;
    let r = n % unit;
    let mut buf = [b'0'; 60];
    let carry = write_fraction(r, unit, &mut buf);
    proof! {
        precise(r as int, unit as int);
        nonnegative(buf@);
        assert(!carry);
    }
    let bytes = fraction(&buf, unit);
    proof! {
        assert(bytes == r) by(nonlinear_arith)
            requires bytes * scale(60) <= r * scale(60) < (bytes + 1) * scale(60),
                     scale(60) > 0;
        lemma_fundamental_div_mod(n as int, unit as int);
        assert(whole * unit == unit * whole) by(nonlinear_arith);
    }
    whole * unit + bytes
}

verus! {
proof fn integer_step(ds: Seq<u8>, n: int)
    requires ds.len() > 0, all_digits(ds, 0, ds.len() as int), n >= 0,
    ensures
        n * scale(ds.len()) + value(ds) ==
            (10 * n + (ds[0] - b'0')) * scale(ds.drop_first().len()) + value(ds.drop_first()),
        n * scale(ds.len()) + value(ds) >= 10 * n + (ds[0] - b'0'),
{
    let rest = ds.drop_first();
    nonnegative(rest);
    let m = scale(rest.len());
    let d = ds[0] - b'0';
    assert(n * (10 * m) + (d * m + value(rest)) == (10 * n + d) * m + value(rest))
        by(nonlinear_arith);
    assert((10 * n + d) * m + value(rest) >= 10 * n + d)
        by(nonlinear_arith) requires n >= 0, d >= 0, m > 0, value(rest) >= 0;
}

// Every named unit divides 10^60, so 60 decimal places suffice.
#[verifier::spinoff_prover]
proof fn unit_properties(s: Seq<u8>)
    ensures
        0 <= unit_size(s) <= 1_152_921_504_606_846_976,
        scale(60) > 0,
        unit_size(s) > 0 ==> scale(60) % unit_size(s) == 0,
{
    assert(scale(60) > 0 && scale(60) % 1 == 0) by(compute);
    assert(scale(60) % pow(1000, 1) == 0 && scale(60) % pow(1024, 1) == 0) by(compute);
    assert(scale(60) % pow(1000, 2) == 0 && scale(60) % pow(1024, 2) == 0) by(compute);
    assert(scale(60) % pow(1000, 3) == 0 && scale(60) % pow(1024, 3) == 0) by(compute);
    assert(scale(60) % pow(1000, 4) == 0 && scale(60) % pow(1024, 4) == 0) by(compute);
    assert(scale(60) % pow(1000, 5) == 0 && scale(60) % pow(1024, 5) == 0) by(compute);
    assert(scale(60) % pow(1000, 6) == 0 && scale(60) % pow(1024, 6) == 0) by(compute);
    reveal(unit_size);
    reveal_with_fuel(pow, 7);
}

// Diagnostics are separate from the grammar and the value.
spec fn diagnostic(s: Seq<u8>, e: Invalid) -> bool {
    if s.len() == 0 { e == Invalid::Empty }
    else if !lexical(s) {
        match e {
            Invalid::Unexpected(i, c) => unexpected(s, i as int)
                && decode_first_scalar(s[i as int..]) == c as u32,
            _ => false,
        }
    } else {
        let u = unit_size(s[pos(s, true)..]);
        if u == 0 { e == Invalid::BadSuffix }
        else if u == 1 { e == Invalid::FractionalByte }
        else { e == Invalid::BadFractional }
    }
}

// The whole part ends at the first non-digit. The suffix starts at the
// first byte that is neither a digit nor a dot.
spec fn cut(s: Seq<u8>, end: int, dot: bool) -> bool {
    &&& 0 <= end <= s.len()
    &&& forall|j: int| 0 <= j < end ==>
        b'0' <= #[trigger] s[j] <= b'9' || (dot && s[j] == b'.')
    &&& end < s.len() ==> !(b'0' <= s[end] <= b'9' || (dot && s[end] == b'.'))
}

spec fn pos(s: Seq<u8>, dot: bool) -> int {
    choose|i: int| cut(s, i, dot)
}

proof fn unique_cut(s: Seq<u8>, i: int, dot: bool)
    requires cut(s, i, dot)
    ensures i == pos(s, dot)
{
    assert(cut(s, pos(s, dot), dot));
}

#[verifier::spinoff_prover]
proof fn suffix_chars(t: Seq<u8>)
    requires unit_size(t) > 0,
    ensures forall|i: int| 0 <= i < t.len() ==> suffix_byte(#[trigger] t[i]),
    decreases t.len(),
{
    reveal(unit_size);
    if t.len() > 0 {
        if t[0] == b' ' {
            suffix_chars(t.drop_first());
            assert forall|i: int| 0 < i < t.len() implies suffix_byte(#[trigger] t[i]) by {
                assert(t[i] == t.drop_first()[i - 1]);
            }
        } else {
            assert(trim(t) == t);
            let name = unit_name(t);
            assert(name.len() == t.len());
            assert(t.len() <= 3);
            assert forall|i: int| 0 <= i < t.len() implies suffix_byte(#[trigger] t[i]) by {
                assert(name[i] == lower(t[i]));
            }
        }
    }
}

// The digits, decimal point and suffix alphabet are disjoint. Thus the
// boundaries are unique, even before we know whether the suffix is valid.
spec fn fields(s: Seq<u8>, w: Seq<u8>, mid: Seq<u8>, t: Seq<u8>) -> bool {
    let a = pos(s, false);
    let b = pos(s, true);
    &&& 0 < a <= b <= s.len()
    &&& w == s[..a]
    &&& mid == s[a..b]
    &&& t == s[b..]
}

#[verifier::spinoff_prover]
proof fn boundaries(s: Seq<u8>, w: Seq<u8>, mid: Seq<u8>, t: Seq<u8>)
    requires pieces(s, w, mid, t),
    ensures lexical(s), fields(s, w, mid, t),
{
    let a = w.len() as int;
    let b = a + mid.len();
    assert forall|i: int| 0 <= i < a implies b'0' <= #[trigger] s[i] <= b'9' by {
        assert(s[i] == w[i]);
    }
    assert forall|i: int| a < i < b implies b'0' <= #[trigger] s[i] <= b'9' by {
        assert(s[i] == mid[i - a]);
    }
    assert forall|i: int| b <= i < s.len() implies suffix_byte(#[trigger] s[i]) by {
        assert(s[i] == t[i - b]);
    }
    if a < b { assert(s[a] == b'.'); }
    if b < s.len() { assert(suffix_byte(s[b])); }
    unique_cut(s, a, false);
    unique_cut(s, b, true);
    assert(w =~= s[..a]);
    assert(mid =~= s[a..b]);
    assert(t =~= s[b..]);
}

// Every spelling in the grammar passes the scanner and has the same
// three fields as the scanner's result.
proof fn grammar(s: Seq<u8>)
    ensures forall|w, f, t| #[trigger] spelling(s, w, f, t) ==>
        lexical(s) && fields(s, w, if f.len() == 0 { f } else { seq![b'.'] + f }, t),
{
    assert forall|w, f, t| #[trigger] spelling(s, w, f, t) implies
        lexical(s) && fields(s, w, if f.len() == 0 { f } else { seq![b'.'] + f }, t) by {
        suffix_chars(t);
        let mid = if f.len() == 0 { f } else { seq![b'.'] + f };
        assert(s =~= w + mid + t);
        boundaries(s, w, mid, t);
    }
}

spec fn decimals(f: Option<&str>) -> Seq<u8> {
    match f { None => Seq::empty(), Some(t) => t.spec_bytes() }
}

// Compare the exact quantities by cross-multiplication. Increasing the
// quantity can never decrease the result. In particular, equal quantities
// give equal byte counts, even in different units or with trailing zeros.
#[verifier::spinoff_prover]
proof fn monotone(w: int, f: Seq<u8>, u: int, v: int, g: Seq<u8>, t: int)
    requires
        all_digits(f, 0, f.len() as int), all_digits(g, 0, g.len() as int),
        (w * scale(f.len()) + value(f)) * u * scale(g.len())
            <= (v * scale(g.len()) + value(g)) * t * scale(f.len()),
    ensures byte_count(w, f, u) <= byte_count(v, g, t),
{
    nonnegative(f);
    nonnegative(g);
    let m = scale(f.len());
    let n = scale(g.len());
    let x = (w * m + value(f)) * u;
    let y = (v * n + value(g)) * t;
    lemma_fundamental_div_mod(x, m);
    lemma_fundamental_div_mod(y, n);
    let a = x / m;
    let b = y / n;
    assert(y < n * (b + 1)) by(nonlinear_arith)
        requires y == n * b + y % n, 0 <= y % n < n;
    assert(a <= b) by(nonlinear_arith)
        requires m > 0, n > 0, x * n <= y * m, m * a <= x, y < n * (b + 1);
}

// Each unit is at least one byte. Capping the whole part early cannot
// change the final byte count, even when the input has thousands of digits.
proof fn combine(w: int, n: u64, digits: Seq<u8>, u: u64, q: u64)
    requires
        n == sat(w), u > 0,
        all_digits(digits, 0, digits.len() as int), exact(digits, u as int, q as int),
    ensures n.saturating_mul(u).saturating_add(q) == byte_count(w, digits, u as int)
{
    nonnegative(digits);
    let m = scale(digits.len());
    let v = value(digits);
    let r = v * u - q * m;
    let total = (w * m + v) * u;
    assert(0 <= r < m) by(nonlinear_arith)
        requires q * m <= v * u < (q + 1) * m, r == v * u - q * m;
    assert(total == m * (w * u + q) + r) by(nonlinear_arith)
        requires total == (w * m + v) * u, r == v * u - q * m;
    lemma_fundamental_div_mod_converse(total, m, w * u + q, r);
    if w > u64::MAX {
        assert(w * u >= u64::MAX && n * u >= u64::MAX) by(nonlinear_arith)
            requires w > u64::MAX, n == u64::MAX, u > 0;
    }
}

}

// before: pub(crate) enum Invalid {
#[verus_verify]

// before: pub(crate) fn parse(s: &str) -> Result<u64, Invalid> {
#[verus_spec(r =>
    ensures parsed(s.spec_bytes(), r),
        r.is_err() ==> diagnostic(s.spec_bytes(), r->Err_0),
)]
#[verifier::spinoff_prover]

// before: let (whole, frac, suffix) = match split(s) {
proof! { grammar(s.spec_bytes()); }

// before: return match tail.chars().next() {
proof! {
    if tail@.len() > 0 { encode_utf8_first_scalar(tail@); }
}

// before: let unit = parse_suffix(suffix.as_bytes()).ok_or(Invalid::BadSuffix)?;
proof! {
    boundaries(s.spec_bytes(), whole.spec_bytes(), middle(frac), suffix.spec_bytes());
    if frac.is_some() {
        assert(decimals(frac) =~= middle(frac).drop_first());
    }
}

// before: Ok(n.saturating_mul(unit).saturating_add(rem))
proof! {
    if frac.is_none() { assert(exact(Seq::empty(), unit as int, 0)); }
    combine(value(whole.spec_bytes()), n, decimals(frac), unit, rem);
    let (s, whole, suffix) = (s.spec_bytes(), whole.spec_bytes(), suffix.spec_bytes());
    if frac.is_some() {
        assert(s =~= whole + seq![b'.'] + decimals(frac) + suffix);
    } else {
        assert(s =~= whole + suffix);
    }
    assert(spelling(s, whole, decimals(frac), suffix));
    assert forall|w, f, t| #[trigger] spelling(s, w, f, t) implies
        w == whole && f == decimals(frac) && t == suffix by {
        assert(f =~= decimals(frac));
    }
}

// before: fn integer(digits: &[u8]) -> Option<u64> {
#[verus_spec(r =>
    requires all_digits(digits@, 0, digits@.len() as int),
    ensures
        r.is_some() == (value(digits@) <= u64::MAX),
        r.is_some() ==> r->Some_0 == value(digits@),
)]
#[verifier::spinoff_prover]

// before: while i < digits.len() {
proof! { assert(digits@[0..] =~= digits@); }
#[verus_spec(
    invariant
        i <= digits.len(),
        value(digits@) == n * scale((digits.len() - i) as nat) + value(digits@[i as int..]),
    decreases digits.len() - i,
)]

// before: let d = u64::from(digits[i] - b'0');
proof! {
    let ds = digits@[i as int..];
    assert(ds.drop_first() =~= digits@[i + 1..]);
    integer_step(ds, n as int);
}

// before: fn parse_suffix(s: &[u8]) -> Option<u64> {
#[verus_spec(r =>
    ensures
        r.is_some() == (unit_size(s@) != 0),
        r.is_some() ==> r->Some_0 == unit_size(s@),
        r.is_some() ==> 1 <= r->Some_0 <= 1_152_921_504_606_846_976,
)]
#[verifier::nonlinear]

// before: if s.is_empty() {
proof! {
    reveal(unit_size);
    reveal_with_fuel(pow, 7);
    let name = unit_name(s@);
    if name.len() == 1 { assert(name =~= seq![name[0]]); }
    if name.len() == 2 { assert(name =~= seq![name[0], name[1]]); }
    if name.len() == 3 { assert(name =~= seq![name[0], name[1], name[2]]); }
}

// before: while start < s.len() && s[start] == b' ' {
proof! { assert(s@[0..] =~= s@); }
#[verus_spec(
    invariant start <= s.len(), trim(s@) == trim(s@[start as int..]),
    decreases s.len() - start,
)]

// before: start += 1;
proof! {
    let rest = s@[start as int..];
    assert(rest[0] == b' ');
    assert(rest.drop_first() =~= s@[start + 1..]);
}

// before: let len = s.len() - start;
proof! {
    assert(trim(s@) =~= s@[start as int..]);
    assert(start < s.len() ==> trim(s@).last() == s@[s.len() - 1]);
    assert(start + 1 < s.len() ==> trim(s@)[1] == s@[start + 1]);
}

// before: match s[start].to_ascii_lowercase() {
proof! { assert(trim(s@)[0] == s@[start as int]); }

// before: fn split(s: &str) -> Result<(&str, Option<&str>, &str), usize> {
#[verus_spec(r =>
    ensures
        r.is_ok() == lexical(s.spec_bytes()),
        r.is_ok() ==> {
            let (w, f, t) = r->Ok_0;
            pieces(s.spec_bytes(), w.spec_bytes(), middle(f), t.spec_bytes())
        },
        r.is_err() ==> is_char_boundary(s.spec_bytes(), r->Err_0 as int),
        r.is_err() && s.spec_bytes().len() > 0 ==> unexpected(s.spec_bytes(), r->Err_0 as int),
)]
#[verifier::spinoff_prover]

// before: let bytes = s.as_bytes();
proof! { encode_utf8_valid_utf8(s@); }

// before: while whole < bytes.len() && bytes[whole].is_ascii_digit() {
#[verus_spec(
    invariant
        whole <= bytes.len(),
        all_digits(bytes@, 0, whole as int),
    decreases bytes.len() - whole,
)]

// before: while end < bytes.len() && bytes[end].is_ascii_digit() {
#[verus_spec(
    invariant
        whole < end <= bytes.len(),
        bytes@[whole as int] == b'.',
        all_digits(bytes@, whole + 1, end as int),
    decreases bytes.len() - end,
)]

// before: while i < bytes.len() {
#[verus_spec(
    invariant
        end <= i <= bytes.len(),
        prefix(bytes@, i as int),
        forall|j: int| end <= j < i ==> suffix_byte(#[trigger] bytes@[j]),
    decreases bytes.len() - i,
)]

// before: match bytes[i].to_ascii_lowercase() {
proof! {
    boundary(bytes@, i as int);
    let s = bytes@;
    if end < i { assert(suffix_byte(s[end as int])); }
    if suffix_byte(s[i as int]) {
        assert(prefix(s, i + 1));
    } else {
        if s[i as int] == b'.' && end == i { assert(s[whole as int] == b'.'); }
        assert(!prefix(s, i + 1) && !prefix(s, s.len() as int));
    }
}

// before: let (number, suffix) = s.split_at(end);
proof! {
    assert(ascii(bytes@, bytes@.len() as int));
    boundary(bytes@, end as int);
}

// before: let (whole, frac) = number.split_at(whole);
proof! {
    encode_utf8_valid_utf8(number@);
    boundary(number.spec_bytes(), whole as int);
}

// before: let frac = if frac.is_empty() { None } else { Some(frac.split_at(1).1) };
proof! {
    if frac.spec_bytes().len() > 0 {
        encode_utf8_valid_utf8(frac@);
        boundary(frac.spec_bytes(), 1);
    }
}

// before: Ok((whole, frac, suffix))
proof! {
    assert(bytes@ =~= whole.spec_bytes() + middle(frac) + suffix.spec_bytes());
}

// before: fn fraction(digits: &[u8], unit: u64) -> u64 {
#[verus_spec(r =>
    requires
        1 <= unit <= 1_152_921_504_606_846_976,
        all_digits(digits@, 0, digits@.len() as int),
    ensures r < unit, exact(digits@, unit as int, r as int),
)]

// before: while i > 0 {
#[verus_spec(
    invariant i <= digits.len(), bytes < unit,
        exact(digits@[i as int..], unit as int, bytes as int),
    decreases i,
)]

// before: bytes = (u64::from(digits[i] - b'0') * unit + bytes) / 10;
proof! {
    let ds = digits@[i as int..];
    assert(ds.drop_first() =~= digits@[i + 1..]);
    prepend(ds, unit as int, bytes as int);
    let d = digits@[i as int] - b'0';
    assert(0 <= d * unit <= 9 * unit) by(nonlinear_arith)
        requires 0 <= d <= 9, 0 <= unit;
}

// before: bytes
proof! { assert(digits@[0..] =~= digits@); }

// before: fn increment(digits: &mut [u8]) -> bool {
#[verus_spec(carry =>
    requires all_digits(old(digits)@, 0, old(digits)@.len() as int),
    ensures
        final(digits)@.len() == old(digits)@.len(),
        all_digits(final(digits)@, 0, final(digits)@.len() as int),
        value(final(digits)@) + (if carry { scale(old(digits)@.len()) } else { 0 })
            == value(old(digits)@) + 1,
)]
#[verifier::spinoff_prover]

// before: while i != 0 {
#[verus_spec(
    invariant
        i <= digits.len(),
        digits@.len() == old(digits)@.len(),
        all_digits(digits@, 0, digits@.len() as int),
        value(digits@) + scale((digits.len() - i) as nat) == value(old(digits)@) + 1,
    decreases i,
)]

// before: if digits[i] != b'9' {
proof! {
    let pos = (digits.len() - i - 1) as nat;
    assert(scale(pos + 1) == 10 * scale(pos));
    if digits@[i as int] != b'9' {
        let new = (digits@[i as int] + 1) as u8;
        write_at(digits@, i as int, new);
    } else {
        write_at(digits@, i as int, b'0');
        assert(value(digits@.update(i as int, b'0')) == value(digits@) - 9 * scale(pos));
    }
}

// before: pub(crate) fn write_fraction(remainder: u64, unit: u64, digits: &mut [u8]) -> bool {
#[verus_spec(carry =>
    requires
        unit <= 1_152_921_504_606_846_976,
        remainder < unit,
        old(digits)@.len() > 0,
        forall|j: int| 0 <= j < old(digits)@.len() ==> #[trigger] old(digits)@[j] == b'0',
    ensures
        final(digits)@.len() == old(digits)@.len(),
        all_digits(final(digits)@, 0, final(digits)@.len() as int),
        value(final(digits)@) + (if carry { scale(old(digits)@.len()) } else { 0 })
            == rounded(remainder * scale(old(digits)@.len()), unit as int),
)]

// before: while i < digits.len() && rem != 0 {
proof! { zero(digits@); }
#[verus_spec(
    invariant
        digits@.len() == old(digits)@.len(),
        i <= digits.len(), rem < unit,
        value(digits@) * unit + rem * scale((digits.len() - i) as nat)
            == remainder * scale(digits@.len()),
        all_digits(digits@, 0, i as int),
        forall|j: int| i <= j < digits.len() ==> #[trigger] digits@[j] == b'0',
    decreases digits.len() - i,
)]

// before: rem *= 10;
proof! {
    let pos = (digits.len() - i - 1) as nat;
    assert(scale((digits.len() - i) as nat) == 10 * scale(pos));
    advance(value(digits@), scale(pos), rem as int, unit as int);
}

// before: digits[i] += (rem / unit) as u8;
proof! {
    lemma_div_by_multiple_is_strongly_ordered(rem as int, 10 * unit, 10, unit as int);
    lemma_div_by_multiple(10, unit as int);
    assert(digits@[i as int] == b'0');
    write_at(digits@, i as int, (b'0' + rem / unit) as u8);
}

// before: let odd = digits[digits.len() - 1] % 2 == 1;
proof! {
    lemma_fundamental_div_mod_converse(remainder * scale(digits@.len()),
        unit as int, value(digits@), rem as int);
    parity(digits@);
}
