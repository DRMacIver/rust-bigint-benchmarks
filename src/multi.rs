//! A differential-testing backend.
//!
//! [`MultiUnsigned`] / [`MultiSigned`] hold the *same* integer in every
//! library at once. Each operation is applied to all of them through the
//! benchmarking traits, and the result is checked for agreement (by decimal
//! string) — so any divergence between libraries panics at construction time.
//! [`All`] ties the two together as a [`Backend`].
//!
//! This is test infrastructure (used by `tests/stateful.rs`), not a benchmark
//! backend: every operation runs N times and cross-checks, which is the whole
//! point but far too slow to time.

use crate::{
    Backend, BenchInt, Dashu, Ibig, Malachite, Num, PrimitiveBackend, PrimitiveInt, SignedInt,
    UnsignedInt, ValueClass,
};
use core::cmp::Ordering;
use core::hash::{Hash, Hasher};
use rand_v08::Rng;

#[cfg(feature = "gmp")]
use crate::Rug;

// ---------------------------------------------------------------------------
// MultiUnsigned
// ---------------------------------------------------------------------------

/// An unsigned integer held in every backend's representation at once.
#[derive(Clone)]
pub struct MultiUnsigned {
    dashu: dashu_int::UBig,
    ibig: ibig::UBig,
    num: num_bigint::BigUint,
    malachite: malachite_nz::natural::Natural,
    #[cfg(feature = "gmp")]
    rug: rug::Integer,
}

/// Build a `MultiUnsigned` from a per-library expression and assert agreement.
/// The `rug` argument is only used under the `gmp` feature (when it's off, the
/// expression is never expanded, so referencing a non-existent `rug` field is
/// fine).
macro_rules! mk_unsigned {
    ($d:expr, $i:expr, $n:expr, $m:expr, $r:expr $(,)?) => {{
        let v = MultiUnsigned {
            dashu: $d,
            ibig: $i,
            num: $n,
            malachite: $m,
            #[cfg(feature = "gmp")]
            rug: $r,
        };
        v.check();
        v
    }};
}

impl MultiUnsigned {
    fn check(&self) {
        let s = self.dashu.to_string();
        assert_eq!(
            self.ibig.to_string(),
            s,
            "ibig != dashu ({} vs {})",
            self.ibig,
            s
        );
        assert_eq!(
            self.num.to_string(),
            s,
            "num != dashu ({} vs {})",
            self.num,
            s
        );
        assert_eq!(
            self.malachite.to_string(),
            s,
            "malachite != dashu ({} vs {})",
            self.malachite,
            s
        );
        #[cfg(feature = "gmp")]
        assert_eq!(
            self.rug.to_string(),
            s,
            "rug != dashu ({} vs {})",
            self.rug,
            s
        );
    }

    /// Spread one dashu value across every library (via its decimal form).
    pub fn from_dashu(d: dashu_int::UBig) -> Self {
        let s = d.to_string();
        mk_unsigned!(
            d,
            <ibig::UBig as BenchInt>::parse(&s),
            <num_bigint::BigUint as BenchInt>::parse(&s),
            <malachite_nz::natural::Natural as BenchInt>::parse(&s),
            <rug::Integer as BenchInt>::parse(&s),
        )
    }
}

impl BenchInt for MultiUnsigned {
    fn parse(s: &str) -> Self {
        mk_unsigned!(
            <dashu_int::UBig as BenchInt>::parse(s),
            <ibig::UBig as BenchInt>::parse(s),
            <num_bigint::BigUint as BenchInt>::parse(s),
            <malachite_nz::natural::Natural as BenchInt>::parse(s),
            <rug::Integer as BenchInt>::parse(s),
        )
    }
    fn add_ref(&self, rhs: &Self) -> Self {
        mk_unsigned!(
            self.dashu.add_ref(&rhs.dashu),
            self.ibig.add_ref(&rhs.ibig),
            self.num.add_ref(&rhs.num),
            self.malachite.add_ref(&rhs.malachite),
            self.rug.add_ref(&rhs.rug),
        )
    }
    fn sub_ref(&self, rhs: &Self) -> Self {
        mk_unsigned!(
            self.dashu.sub_ref(&rhs.dashu),
            self.ibig.sub_ref(&rhs.ibig),
            self.num.sub_ref(&rhs.num),
            self.malachite.sub_ref(&rhs.malachite),
            self.rug.sub_ref(&rhs.rug),
        )
    }
    fn mul_ref(&self, rhs: &Self) -> Self {
        mk_unsigned!(
            self.dashu.mul_ref(&rhs.dashu),
            self.ibig.mul_ref(&rhs.ibig),
            self.num.mul_ref(&rhs.num),
            self.malachite.mul_ref(&rhs.malachite),
            self.rug.mul_ref(&rhs.rug),
        )
    }
    fn div_ref(&self, rhs: &Self) -> Self {
        mk_unsigned!(
            self.dashu.div_ref(&rhs.dashu),
            self.ibig.div_ref(&rhs.ibig),
            self.num.div_ref(&rhs.num),
            self.malachite.div_ref(&rhs.malachite),
            self.rug.div_ref(&rhs.rug),
        )
    }
    fn bitand_ref(&self, rhs: &Self) -> Self {
        mk_unsigned!(
            self.dashu.bitand_ref(&rhs.dashu),
            self.ibig.bitand_ref(&rhs.ibig),
            self.num.bitand_ref(&rhs.num),
            self.malachite.bitand_ref(&rhs.malachite),
            self.rug.bitand_ref(&rhs.rug),
        )
    }
    fn bitxor_ref(&self, rhs: &Self) -> Self {
        mk_unsigned!(
            self.dashu.bitxor_ref(&rhs.dashu),
            self.ibig.bitxor_ref(&rhs.ibig),
            self.num.bitxor_ref(&rhs.num),
            self.malachite.bitxor_ref(&rhs.malachite),
            self.rug.bitxor_ref(&rhs.rug),
        )
    }
    fn shl_ref(&self, bits: usize) -> Self {
        mk_unsigned!(
            self.dashu.shl_ref(bits),
            self.ibig.shl_ref(bits),
            self.num.shl_ref(bits),
            self.malachite.shl_ref(bits),
            self.rug.shl_ref(bits),
        )
    }
    fn shr_ref(&self, bits: usize) -> Self {
        mk_unsigned!(
            self.dashu.shr_ref(bits),
            self.ibig.shr_ref(bits),
            self.num.shr_ref(bits),
            self.malachite.shr_ref(bits),
            self.rug.shr_ref(bits),
        )
    }
    fn add_assign_ref(&mut self, rhs: &Self) {
        self.dashu.add_assign_ref(&rhs.dashu);
        self.ibig.add_assign_ref(&rhs.ibig);
        self.num.add_assign_ref(&rhs.num);
        self.malachite.add_assign_ref(&rhs.malachite);
        #[cfg(feature = "gmp")]
        self.rug.add_assign_ref(&rhs.rug);
        self.check();
    }
    fn sub_assign_ref(&mut self, rhs: &Self) {
        self.dashu.sub_assign_ref(&rhs.dashu);
        self.ibig.sub_assign_ref(&rhs.ibig);
        self.num.sub_assign_ref(&rhs.num);
        self.malachite.sub_assign_ref(&rhs.malachite);
        #[cfg(feature = "gmp")]
        self.rug.sub_assign_ref(&rhs.rug);
        self.check();
    }
    fn bitxor_assign_ref(&mut self, rhs: &Self) {
        self.dashu.bitxor_assign_ref(&rhs.dashu);
        self.ibig.bitxor_assign_ref(&rhs.ibig);
        self.num.bitxor_assign_ref(&rhs.num);
        self.malachite.bitxor_assign_ref(&rhs.malachite);
        #[cfg(feature = "gmp")]
        self.rug.bitxor_assign_ref(&rhs.rug);
        self.check();
    }
}

impl UnsignedInt for MultiUnsigned {
    fn from_u64(v: u64) -> Self {
        mk_unsigned!(
            <dashu_int::UBig as UnsignedInt>::from_u64(v),
            <ibig::UBig as UnsignedInt>::from_u64(v),
            <num_bigint::BigUint as UnsignedInt>::from_u64(v),
            <malachite_nz::natural::Natural as UnsignedInt>::from_u64(v),
            <rug::Integer as UnsignedInt>::from_u64(v),
        )
    }
    fn from_u128(v: u128) -> Self {
        mk_unsigned!(
            <dashu_int::UBig as UnsignedInt>::from_u128(v),
            <ibig::UBig as UnsignedInt>::from_u128(v),
            <num_bigint::BigUint as UnsignedInt>::from_u128(v),
            <malachite_nz::natural::Natural as UnsignedInt>::from_u128(v),
            <rug::Integer as UnsignedInt>::from_u128(v),
        )
    }
    fn add_assign_u64(&mut self, rhs: u64) {
        self.dashu.add_assign_u64(rhs);
        self.ibig.add_assign_u64(rhs);
        self.num.add_assign_u64(rhs);
        self.malachite.add_assign_u64(rhs);
        #[cfg(feature = "gmp")]
        self.rug.add_assign_u64(rhs);
        self.check();
    }
    fn add_assign_u128(&mut self, rhs: u128) {
        self.dashu.add_assign_u128(rhs);
        self.ibig.add_assign_u128(rhs);
        self.num.add_assign_u128(rhs);
        self.malachite.add_assign_u128(rhs);
        #[cfg(feature = "gmp")]
        self.rug.add_assign_u128(rhs);
        self.check();
    }
}

impl PrimitiveInt for MultiUnsigned {
    fn pow_exp(&self, exp: usize) -> Self {
        mk_unsigned!(
            self.dashu.pow_exp(exp),
            self.ibig.pow_exp(exp),
            self.num.pow_exp(exp),
            self.malachite.pow_exp(exp),
            self.rug.pow_exp(exp),
        )
    }
    fn gcd(&self, rhs: &Self) -> Self {
        // Fully qualified: `rug::Integer` has an inherent `gcd` that would
        // otherwise shadow the trait method (and move `self`).
        mk_unsigned!(
            PrimitiveInt::gcd(&self.dashu, &rhs.dashu),
            PrimitiveInt::gcd(&self.ibig, &rhs.ibig),
            PrimitiveInt::gcd(&self.num, &rhs.num),
            PrimitiveInt::gcd(&self.malachite, &rhs.malachite),
            PrimitiveInt::gcd(&self.rug, &rhs.rug),
        )
    }
    fn gcd_ext_blackbox(&self, rhs: &Self) {
        // Cofactor types differ between libraries, so only exercise the path.
        self.dashu.gcd_ext_blackbox(&rhs.dashu);
        self.ibig.gcd_ext_blackbox(&rhs.ibig);
        self.num.gcd_ext_blackbox(&rhs.num);
        self.malachite.gcd_ext_blackbox(&rhs.malachite);
        #[cfg(feature = "gmp")]
        self.rug.gcd_ext_blackbox(&rhs.rug);
    }
    fn to_radix_string(&self, radix: u32) -> String {
        let s = self.dashu.to_radix_string(radix);
        assert_eq!(
            self.ibig.to_radix_string(radix),
            s,
            "ibig radix {radix} != dashu"
        );
        assert_eq!(
            self.num.to_radix_string(radix),
            s,
            "num radix {radix} != dashu"
        );
        assert_eq!(
            self.malachite.to_radix_string(radix),
            s,
            "malachite radix {radix} != dashu"
        );
        #[cfg(feature = "gmp")]
        assert_eq!(
            self.rug.to_radix_string(radix),
            s,
            "rug radix {radix} != dashu"
        );
        s
    }
    fn from_radix(s: &str, radix: u32) -> Self {
        mk_unsigned!(
            <dashu_int::UBig as PrimitiveInt>::from_radix(s, radix),
            <ibig::UBig as PrimitiveInt>::from_radix(s, radix),
            <num_bigint::BigUint as PrimitiveInt>::from_radix(s, radix),
            <malachite_nz::natural::Natural as PrimitiveInt>::from_radix(s, radix),
            <rug::Integer as PrimitiveInt>::from_radix(s, radix),
        )
    }
    fn write_hex(&self, out: &mut String) {
        let mut s = String::new();
        self.dashu.write_hex(&mut s);
        let mut t = String::new();
        self.ibig.write_hex(&mut t);
        assert_eq!(t, s, "ibig hex != dashu");
        t.clear();
        self.num.write_hex(&mut t);
        assert_eq!(t, s, "num hex != dashu");
        t.clear();
        self.malachite.write_hex(&mut t);
        assert_eq!(t, s, "malachite hex != dashu");
        #[cfg(feature = "gmp")]
        {
            t.clear();
            self.rug.write_hex(&mut t);
            assert_eq!(t, s, "rug hex != dashu");
        }
        out.push_str(&s);
    }
}

impl PartialEq for MultiUnsigned {
    fn eq(&self, other: &Self) -> bool {
        let r = self.dashu == other.dashu;
        assert_eq!(self.ibig == other.ibig, r, "ibig eq disagreed");
        assert_eq!(self.num == other.num, r, "num eq disagreed");
        assert_eq!(
            self.malachite == other.malachite,
            r,
            "malachite eq disagreed"
        );
        #[cfg(feature = "gmp")]
        assert_eq!(self.rug == other.rug, r, "rug eq disagreed");
        r
    }
}
impl Eq for MultiUnsigned {}
impl Ord for MultiUnsigned {
    fn cmp(&self, other: &Self) -> Ordering {
        let r = self.dashu.cmp(&other.dashu);
        assert_eq!(self.ibig.cmp(&other.ibig), r, "ibig cmp disagreed");
        assert_eq!(self.num.cmp(&other.num), r, "num cmp disagreed");
        assert_eq!(
            self.malachite.cmp(&other.malachite),
            r,
            "malachite cmp disagreed"
        );
        #[cfg(feature = "gmp")]
        assert_eq!(self.rug.cmp(&other.rug), r, "rug cmp disagreed");
        r
    }
}
impl PartialOrd for MultiUnsigned {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Hash for MultiUnsigned {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Hash the canonical value; all fields are equal by construction.
        self.dashu.hash(state);
    }
}
impl core::fmt::Display for MultiUnsigned {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.dashu)
    }
}
impl core::fmt::Debug for MultiUnsigned {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "MultiUnsigned({})", self.dashu)
    }
}

// ---------------------------------------------------------------------------
// MultiSigned
// ---------------------------------------------------------------------------

/// A signed integer held in every backend's representation at once.
#[derive(Clone)]
pub struct MultiSigned {
    dashu: dashu_int::IBig,
    ibig: ibig::IBig,
    num: num_bigint::BigInt,
    malachite: malachite_nz::integer::Integer,
    #[cfg(feature = "gmp")]
    rug: rug::Integer,
}

macro_rules! mk_signed {
    ($d:expr, $i:expr, $n:expr, $m:expr, $r:expr $(,)?) => {{
        let v = MultiSigned {
            dashu: $d,
            ibig: $i,
            num: $n,
            malachite: $m,
            #[cfg(feature = "gmp")]
            rug: $r,
        };
        v.check();
        v
    }};
}

impl MultiSigned {
    fn check(&self) {
        let s = self.dashu.to_string();
        assert_eq!(
            self.ibig.to_string(),
            s,
            "ibig != dashu ({} vs {})",
            self.ibig,
            s
        );
        assert_eq!(
            self.num.to_string(),
            s,
            "num != dashu ({} vs {})",
            self.num,
            s
        );
        assert_eq!(
            self.malachite.to_string(),
            s,
            "malachite != dashu ({} vs {})",
            self.malachite,
            s
        );
        #[cfg(feature = "gmp")]
        assert_eq!(
            self.rug.to_string(),
            s,
            "rug != dashu ({} vs {})",
            self.rug,
            s
        );
    }

    /// True when the value is `< 0` (cross-checked against zero).
    pub fn is_negative(&self) -> bool {
        *self < <Self as SignedInt>::from_i64(0)
    }

    pub fn from_dashu(d: dashu_int::IBig) -> Self {
        let s = d.to_string();
        mk_signed!(
            d,
            <ibig::IBig as BenchInt>::parse(&s),
            <num_bigint::BigInt as BenchInt>::parse(&s),
            <malachite_nz::integer::Integer as BenchInt>::parse(&s),
            <rug::Integer as BenchInt>::parse(&s),
        )
    }
}

impl BenchInt for MultiSigned {
    fn parse(s: &str) -> Self {
        mk_signed!(
            <dashu_int::IBig as BenchInt>::parse(s),
            <ibig::IBig as BenchInt>::parse(s),
            <num_bigint::BigInt as BenchInt>::parse(s),
            <malachite_nz::integer::Integer as BenchInt>::parse(s),
            <rug::Integer as BenchInt>::parse(s),
        )
    }
    fn add_ref(&self, rhs: &Self) -> Self {
        mk_signed!(
            self.dashu.add_ref(&rhs.dashu),
            self.ibig.add_ref(&rhs.ibig),
            self.num.add_ref(&rhs.num),
            self.malachite.add_ref(&rhs.malachite),
            self.rug.add_ref(&rhs.rug),
        )
    }
    fn sub_ref(&self, rhs: &Self) -> Self {
        mk_signed!(
            self.dashu.sub_ref(&rhs.dashu),
            self.ibig.sub_ref(&rhs.ibig),
            self.num.sub_ref(&rhs.num),
            self.malachite.sub_ref(&rhs.malachite),
            self.rug.sub_ref(&rhs.rug),
        )
    }
    fn mul_ref(&self, rhs: &Self) -> Self {
        mk_signed!(
            self.dashu.mul_ref(&rhs.dashu),
            self.ibig.mul_ref(&rhs.ibig),
            self.num.mul_ref(&rhs.num),
            self.malachite.mul_ref(&rhs.malachite),
            self.rug.mul_ref(&rhs.rug),
        )
    }
    fn div_ref(&self, rhs: &Self) -> Self {
        mk_signed!(
            self.dashu.div_ref(&rhs.dashu),
            self.ibig.div_ref(&rhs.ibig),
            self.num.div_ref(&rhs.num),
            self.malachite.div_ref(&rhs.malachite),
            self.rug.div_ref(&rhs.rug),
        )
    }
    fn bitand_ref(&self, rhs: &Self) -> Self {
        mk_signed!(
            self.dashu.bitand_ref(&rhs.dashu),
            self.ibig.bitand_ref(&rhs.ibig),
            self.num.bitand_ref(&rhs.num),
            self.malachite.bitand_ref(&rhs.malachite),
            self.rug.bitand_ref(&rhs.rug),
        )
    }
    fn bitxor_ref(&self, rhs: &Self) -> Self {
        mk_signed!(
            self.dashu.bitxor_ref(&rhs.dashu),
            self.ibig.bitxor_ref(&rhs.ibig),
            self.num.bitxor_ref(&rhs.num),
            self.malachite.bitxor_ref(&rhs.malachite),
            self.rug.bitxor_ref(&rhs.rug),
        )
    }
    fn shl_ref(&self, bits: usize) -> Self {
        mk_signed!(
            self.dashu.shl_ref(bits),
            self.ibig.shl_ref(bits),
            self.num.shl_ref(bits),
            self.malachite.shl_ref(bits),
            self.rug.shl_ref(bits),
        )
    }
    fn shr_ref(&self, bits: usize) -> Self {
        mk_signed!(
            self.dashu.shr_ref(bits),
            self.ibig.shr_ref(bits),
            self.num.shr_ref(bits),
            self.malachite.shr_ref(bits),
            self.rug.shr_ref(bits),
        )
    }
    fn add_assign_ref(&mut self, rhs: &Self) {
        self.dashu.add_assign_ref(&rhs.dashu);
        self.ibig.add_assign_ref(&rhs.ibig);
        self.num.add_assign_ref(&rhs.num);
        self.malachite.add_assign_ref(&rhs.malachite);
        #[cfg(feature = "gmp")]
        self.rug.add_assign_ref(&rhs.rug);
        self.check();
    }
    fn sub_assign_ref(&mut self, rhs: &Self) {
        self.dashu.sub_assign_ref(&rhs.dashu);
        self.ibig.sub_assign_ref(&rhs.ibig);
        self.num.sub_assign_ref(&rhs.num);
        self.malachite.sub_assign_ref(&rhs.malachite);
        #[cfg(feature = "gmp")]
        self.rug.sub_assign_ref(&rhs.rug);
        self.check();
    }
    fn bitxor_assign_ref(&mut self, rhs: &Self) {
        self.dashu.bitxor_assign_ref(&rhs.dashu);
        self.ibig.bitxor_assign_ref(&rhs.ibig);
        self.num.bitxor_assign_ref(&rhs.num);
        self.malachite.bitxor_assign_ref(&rhs.malachite);
        #[cfg(feature = "gmp")]
        self.rug.bitxor_assign_ref(&rhs.rug);
        self.check();
    }
}

impl SignedInt for MultiSigned {
    fn from_i64(v: i64) -> Self {
        mk_signed!(
            <dashu_int::IBig as SignedInt>::from_i64(v),
            <ibig::IBig as SignedInt>::from_i64(v),
            <num_bigint::BigInt as SignedInt>::from_i64(v),
            <malachite_nz::integer::Integer as SignedInt>::from_i64(v),
            <rug::Integer as SignedInt>::from_i64(v),
        )
    }
    fn from_i128(v: i128) -> Self {
        mk_signed!(
            <dashu_int::IBig as SignedInt>::from_i128(v),
            <ibig::IBig as SignedInt>::from_i128(v),
            <num_bigint::BigInt as SignedInt>::from_i128(v),
            <malachite_nz::integer::Integer as SignedInt>::from_i128(v),
            <rug::Integer as SignedInt>::from_i128(v),
        )
    }
    fn from_u64(v: u64) -> Self {
        mk_signed!(
            <dashu_int::IBig as SignedInt>::from_u64(v),
            <ibig::IBig as SignedInt>::from_u64(v),
            <num_bigint::BigInt as SignedInt>::from_u64(v),
            <malachite_nz::integer::Integer as SignedInt>::from_u64(v),
            <rug::Integer as SignedInt>::from_u64(v),
        )
    }
    fn from_u128(v: u128) -> Self {
        mk_signed!(
            <dashu_int::IBig as SignedInt>::from_u128(v),
            <ibig::IBig as SignedInt>::from_u128(v),
            <num_bigint::BigInt as SignedInt>::from_u128(v),
            <malachite_nz::integer::Integer as SignedInt>::from_u128(v),
            <rug::Integer as SignedInt>::from_u128(v),
        )
    }
    fn try_to_i128(&self) -> Option<i128> {
        let r = self.dashu.try_to_i128();
        assert_eq!(self.ibig.try_to_i128(), r, "ibig try_to_i128 disagreed");
        assert_eq!(self.num.try_to_i128(), r, "num try_to_i128 disagreed");
        assert_eq!(
            self.malachite.try_to_i128(),
            r,
            "malachite try_to_i128 disagreed"
        );
        #[cfg(feature = "gmp")]
        assert_eq!(self.rug.try_to_i128(), r, "rug try_to_i128 disagreed");
        r
    }
    fn add_assign_i64(&mut self, rhs: i64) {
        self.dashu.add_assign_i64(rhs);
        self.ibig.add_assign_i64(rhs);
        self.num.add_assign_i64(rhs);
        self.malachite.add_assign_i64(rhs);
        #[cfg(feature = "gmp")]
        self.rug.add_assign_i64(rhs);
        self.check();
    }
    fn add_assign_i128(&mut self, rhs: i128) {
        self.dashu.add_assign_i128(rhs);
        self.ibig.add_assign_i128(rhs);
        self.num.add_assign_i128(rhs);
        self.malachite.add_assign_i128(rhs);
        #[cfg(feature = "gmp")]
        self.rug.add_assign_i128(rhs);
        self.check();
    }
}

impl PartialEq for MultiSigned {
    fn eq(&self, other: &Self) -> bool {
        let r = self.dashu == other.dashu;
        assert_eq!(self.ibig == other.ibig, r, "ibig eq disagreed");
        assert_eq!(self.num == other.num, r, "num eq disagreed");
        assert_eq!(
            self.malachite == other.malachite,
            r,
            "malachite eq disagreed"
        );
        #[cfg(feature = "gmp")]
        assert_eq!(self.rug == other.rug, r, "rug eq disagreed");
        r
    }
}
impl Eq for MultiSigned {}
impl Ord for MultiSigned {
    fn cmp(&self, other: &Self) -> Ordering {
        let r = self.dashu.cmp(&other.dashu);
        assert_eq!(self.ibig.cmp(&other.ibig), r, "ibig cmp disagreed");
        assert_eq!(self.num.cmp(&other.num), r, "num cmp disagreed");
        assert_eq!(
            self.malachite.cmp(&other.malachite),
            r,
            "malachite cmp disagreed"
        );
        #[cfg(feature = "gmp")]
        assert_eq!(self.rug.cmp(&other.rug), r, "rug cmp disagreed");
        r
    }
}
impl PartialOrd for MultiSigned {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Hash for MultiSigned {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.dashu.hash(state);
    }
}
impl core::fmt::Display for MultiSigned {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.dashu)
    }
}
impl core::fmt::Debug for MultiSigned {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "MultiSigned({})", self.dashu)
    }
}

// ---------------------------------------------------------------------------
// The `All` backend
// ---------------------------------------------------------------------------

/// Backend that runs every library at once and cross-checks them.
pub struct All;

impl Backend for All {
    const NAME: &'static str = "all";
    type Unsigned = MultiUnsigned;
    type Signed = MultiSigned;

    fn sample_unsigned<R: Rng>(class: ValueClass, rng: &mut R) -> MultiUnsigned {
        MultiUnsigned::from_dashu(crate::sample_ubig(class, rng))
    }
    fn sample_signed<R: Rng>(class: ValueClass, rng: &mut R) -> MultiSigned {
        MultiSigned::from_dashu(crate::sample_ibig(class, rng))
    }
    fn magnitude(value: MultiSigned) -> MultiUnsigned {
        mk_unsigned!(
            <Dashu as Backend>::magnitude(value.dashu),
            <Ibig as Backend>::magnitude(value.ibig),
            <Num as Backend>::magnitude(value.num),
            <Malachite as Backend>::magnitude(value.malachite),
            <Rug as Backend>::magnitude(value.rug),
        )
    }
    fn unsigned_to_signed(value: MultiUnsigned) -> MultiSigned {
        mk_signed!(
            <Dashu as Backend>::unsigned_to_signed(value.dashu),
            <Ibig as Backend>::unsigned_to_signed(value.ibig),
            <Num as Backend>::unsigned_to_signed(value.num),
            <Malachite as Backend>::unsigned_to_signed(value.malachite),
            <Rug as Backend>::unsigned_to_signed(value.rug),
        )
    }
}

impl PrimitiveBackend for All {
    fn sample_unsigned_bits<R: Rng>(bits: usize, rng: &mut R) -> MultiUnsigned {
        MultiUnsigned::from_dashu(crate::random_ubig(bits, rng))
    }
    fn mod_mul(a: &MultiUnsigned, b: &MultiUnsigned, m: &MultiUnsigned) -> MultiUnsigned {
        mk_unsigned!(
            <Dashu as PrimitiveBackend>::mod_mul(&a.dashu, &b.dashu, &m.dashu),
            <Ibig as PrimitiveBackend>::mod_mul(&a.ibig, &b.ibig, &m.ibig),
            <Num as PrimitiveBackend>::mod_mul(&a.num, &b.num, &m.num),
            <Malachite as PrimitiveBackend>::mod_mul(&a.malachite, &b.malachite, &m.malachite),
            <Rug as PrimitiveBackend>::mod_mul(&a.rug, &b.rug, &m.rug),
        )
    }
    fn mod_pow(a: &MultiUnsigned, exp: &MultiUnsigned, m: &MultiUnsigned) -> MultiUnsigned {
        mk_unsigned!(
            <Dashu as PrimitiveBackend>::mod_pow(&a.dashu, &exp.dashu, &m.dashu),
            <Ibig as PrimitiveBackend>::mod_pow(&a.ibig, &exp.ibig, &m.ibig),
            <Num as PrimitiveBackend>::mod_pow(&a.num, &exp.num, &m.num),
            <Malachite as PrimitiveBackend>::mod_pow(&a.malachite, &exp.malachite, &m.malachite),
            <Rug as PrimitiveBackend>::mod_pow(&a.rug, &exp.rug, &m.rug),
        )
    }
}
