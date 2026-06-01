//! Differential, stateful property tests.
//!
//! Every value lives in a [`MultiUnsigned`] / [`MultiSigned`] wrapper that holds
//! the same integer in *every* library at once (dashu, ibig, num-bigint,
//! malachite, and — under the `gmp` feature — rug). The wrapper implements the
//! benchmarking traits by delegating to each library and cross-checks the
//! results on construction, so any divergence panics immediately with a
//! shrinkable counterexample.
//!
//! These two state machines build up a pool of such wrappers and drive them
//! through *every* operation in the benchmarking traits, so the libraries are
//! checked for agreement across the whole surface the benchmarks exercise.

use bigint_benchmarks::multi::{All, MultiSigned, MultiUnsigned};
use bigint_benchmarks::{
    Backend, BenchInt, PrimitiveBackend, PrimitiveInt, SignedInt, UnsignedInt,
};
use hegel::generators as gs;
use hegel::stateful::{variables, Variables};
use hegel::TestCase;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Radices exercised by the radix round-trip rules.
const RADICES: &[u32] = &[2, 8, 10, 16];

// ===========================================================================
// Unsigned
// ===========================================================================

/// Boundary magnitudes worth seeding the pool with directly.
const U_EDGES: &[u128] = &[
    0,
    1,
    2,
    u8::MAX as u128,
    u16::MAX as u128,
    u32::MAX as u128,
    1 << 63,
    u64::MAX as u128,
    1 << 64,
    1 << 100,
    u128::MAX,
];

struct UnsignedMachine {
    pool: Variables<MultiUnsigned>,
}

#[hegel::state_machine]
impl UnsignedMachine {
    // --- seeding (constructors) -------------------------------------------

    #[rule]
    fn seed_u64(&mut self, tc: TestCase) {
        let v: u64 = tc.draw(gs::integers());
        self.pool.add(MultiUnsigned::from_u64(v));
    }

    #[rule]
    fn seed_u128(&mut self, tc: TestCase) {
        let v: u128 = tc.draw(gs::integers());
        self.pool.add(MultiUnsigned::from_u128(v));
    }

    #[rule]
    fn seed_edge(&mut self, tc: TestCase) {
        let i: usize = tc.draw(gs::integers::<usize>().max_value(U_EDGES.len() - 1));
        self.pool.add(MultiUnsigned::from_u128(U_EDGES[i]));
    }

    // --- by-reference binary operators ------------------------------------

    #[rule]
    fn add(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.add_ref(&b));
    }

    #[rule]
    fn sub(&mut self, _tc: TestCase) {
        // Order the operands so the unsigned subtraction can't underflow.
        let x = self.pool.draw().clone();
        let y = self.pool.draw().clone();
        let (hi, lo) = if x >= y { (x, y) } else { (y, x) };
        self.pool.add(hi.sub_ref(&lo));
    }

    #[rule]
    fn mul(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.mul_ref(&b));
    }

    #[rule]
    fn div(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        tc.assume(b != MultiUnsigned::from_u64(0));
        self.pool.add(a.div_ref(&b));
    }

    #[rule]
    fn bitand(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.bitand_ref(&b));
    }

    #[rule]
    fn bitxor(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.bitxor_ref(&b));
    }

    #[rule]
    fn shl(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let bits: usize = tc.draw(gs::integers::<usize>().max_value(256));
        self.pool.add(a.shl_ref(bits));
    }

    #[rule]
    fn shr(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let bits: usize = tc.draw(gs::integers::<usize>().max_value(256));
        self.pool.add(a.shr_ref(bits));
    }

    // --- in-place operators -----------------------------------------------

    #[rule]
    fn add_assign(&mut self, _tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        a.add_assign_ref(&b);
        self.pool.add(a);
    }

    #[rule]
    fn sub_assign(&mut self, _tc: TestCase) {
        let x = self.pool.draw().clone();
        let y = self.pool.draw().clone();
        let (mut hi, lo) = if x >= y { (x, y) } else { (y, x) };
        hi.sub_assign_ref(&lo);
        self.pool.add(hi);
    }

    #[rule]
    fn bitxor_assign(&mut self, _tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        a.bitxor_assign_ref(&b);
        self.pool.add(a);
    }

    #[rule]
    fn add_assign_u64(&mut self, tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let v: u64 = tc.draw(gs::integers());
        a.add_assign_u64(v);
        self.pool.add(a);
    }

    #[rule]
    fn add_assign_u128(&mut self, tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let v: u128 = tc.draw(gs::integers());
        a.add_assign_u128(v);
        self.pool.add(a);
    }

    // --- primitive-only operations ----------------------------------------

    #[rule]
    fn pow(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let exp: usize = tc.draw(gs::integers::<usize>().max_value(8));
        self.pool.add(a.pow_exp(exp));
    }

    #[rule]
    fn gcd(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        // dashu documents gcd(0, 0) as undefined (it panics); the benchmarks
        // never hit it, so exclude the both-zero case.
        tc.assume(!(a == MultiUnsigned::from_u64(0) && b == MultiUnsigned::from_u64(0)));
        self.pool.add(a.gcd(&b));
    }

    #[rule]
    fn gcd_ext(&mut self, tc: TestCase) {
        // Cofactors are not comparable between libraries; this just exercises
        // each library's extended-gcd path (and that it agrees on the gcd).
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        tc.assume(!(a == MultiUnsigned::from_u64(0) && b == MultiUnsigned::from_u64(0)));
        // dashu-int 0.4.2's native extended GCD panics in release for large
        // operands with a size disparity (e.g. gcd_ext(2^320, 2^160) trips
        // `assert!(lhs_len >= n)` in its division), so keep both operands below
        // the 5-word half-GCD threshold. Remove once a fixed dashu is released.
        let limit = MultiUnsigned::from_u64(1).shl_ref(256);
        tc.assume(a < limit && b < limit);
        a.gcd_ext_blackbox(&b);
    }

    #[rule]
    fn radix_roundtrip(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let radix = RADICES[tc.draw(gs::integers::<usize>().max_value(RADICES.len() - 1))];
        let text = a.to_radix_string(radix);
        let back = MultiUnsigned::from_radix(&text, radix);
        assert_eq!(back, a, "radix-{radix} round-trip changed the value");
        self.pool.add(back);
    }

    #[rule]
    fn hex_roundtrip(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let mut text = String::new();
        a.write_hex(&mut text);
        let back = MultiUnsigned::from_radix(&text, 16);
        assert_eq!(
            back, a,
            "write_hex / from_radix(16) round-trip changed the value"
        );
    }

    #[rule]
    fn parse_roundtrip(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let back = MultiUnsigned::parse(&a.to_string());
        assert_eq!(back, a, "decimal parse round-trip changed the value");
    }

    #[rule]
    fn signed_roundtrip(&mut self, _tc: TestCase) {
        // `unsigned_to_signed` then `magnitude` is the identity on non-negatives.
        let a = self.pool.draw().clone();
        let back = All::magnitude(All::unsigned_to_signed(a.clone()));
        assert_eq!(
            back, a,
            "unsigned_to_signed / magnitude round-trip changed the value"
        );
    }

    #[rule]
    fn mod_mul(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        let m = self.pool.draw().clone();
        tc.assume(m != MultiUnsigned::from_u64(0));
        self.pool.add(All::mod_mul(&a, &b, &m));
    }

    #[rule]
    fn mod_pow(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        // Keep the exponent's bit length bounded so this stays cheap.
        let exp = MultiUnsigned::from_u64(tc.draw(gs::integers()));
        let m = self.pool.draw().clone();
        // Modulus 1 is the trivial ring (dashu's ConstDivisor can't represent
        // it); the benchmark only ever uses large moduli.
        tc.assume(m >= MultiUnsigned::from_u64(2));
        // Reduce the base into `[0, m)` — the conventional modpow domain. (A
        // debug_assert in num-modular's Barrett reducer, reached via dashu's
        // ConstDivisor, fires when the base far exceeds m, even though the
        // release result is correct; the benchmark runs in release.)
        let base = a.sub_ref(&a.div_ref(&m).mul_ref(&m));
        self.pool.add(All::mod_pow(&base, &exp, &m));
    }

    // --- comparison / hashing ---------------------------------------------

    #[rule]
    fn check_order(&mut self, _tc: TestCase) {
        let a = self.pool.draw();
        let b = self.pool.draw();
        // Both cross-check that every library agrees.
        let _ = a.cmp(b);
        let _ = a == b;
    }

    #[rule]
    fn check_hash(&mut self, _tc: TestCase) {
        let a = self.pool.draw();
        let mut h = DefaultHasher::new();
        a.hash(&mut h);
        let _ = h.finish();
    }
}

#[hegel::test(test_cases = 1000)]
fn unsigned_libraries_agree(tc: TestCase) {
    let mut machine = UnsignedMachine {
        pool: variables(&tc),
    };
    machine.pool.add(MultiUnsigned::from_u64(0));
    machine.pool.add(MultiUnsigned::from_u64(1));
    hegel::stateful::run(machine, tc);
}

// ===========================================================================
// Signed
// ===========================================================================

const I_EDGES: &[i128] = &[
    0,
    1,
    -1,
    2,
    -2,
    i8::MIN as i128,
    i8::MAX as i128,
    i32::MIN as i128,
    i32::MAX as i128,
    i64::MIN as i128,
    i64::MAX as i128,
    i128::MIN,
    i128::MAX,
];

struct SignedMachine {
    pool: Variables<MultiSigned>,
}

impl SignedMachine {
    /// `|x|` as a (non-negative) signed value, routed through the trait ops.
    fn abs(x: MultiSigned) -> MultiSigned {
        All::unsigned_to_signed(All::magnitude(x))
    }
}

#[hegel::state_machine]
impl SignedMachine {
    // --- seeding (constructors) -------------------------------------------

    #[rule]
    fn seed_i64(&mut self, tc: TestCase) {
        let v: i64 = tc.draw(gs::integers());
        self.pool.add(MultiSigned::from_i64(v));
    }

    #[rule]
    fn seed_i128(&mut self, tc: TestCase) {
        let v: i128 = tc.draw(gs::integers());
        self.pool.add(MultiSigned::from_i128(v));
    }

    #[rule]
    fn seed_u64(&mut self, tc: TestCase) {
        let v: u64 = tc.draw(gs::integers());
        self.pool.add(MultiSigned::from_u64(v));
    }

    #[rule]
    fn seed_u128(&mut self, tc: TestCase) {
        let v: u128 = tc.draw(gs::integers());
        self.pool.add(MultiSigned::from_u128(v));
    }

    #[rule]
    fn seed_edge(&mut self, tc: TestCase) {
        let i: usize = tc.draw(gs::integers::<usize>().max_value(I_EDGES.len() - 1));
        self.pool.add(MultiSigned::from_i128(I_EDGES[i]));
    }

    // --- by-reference binary operators ------------------------------------

    #[rule]
    fn add(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.add_ref(&b));
    }

    #[rule]
    fn sub(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.sub_ref(&b));
    }

    #[rule]
    fn negate(&mut self, _tc: TestCase) {
        // No negation in the traits; `0 - a` is the equivalent and exercises
        // sign-flipping subtraction.
        let a = self.pool.draw().clone();
        self.pool.add(MultiSigned::from_i64(0).sub_ref(&a));
    }

    #[rule]
    fn mul(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.mul_ref(&b));
    }

    #[rule]
    fn div(&mut self, tc: TestCase) {
        // Restrict to non-negative operands: libraries legitimately differ on
        // the rounding convention for signed division, which is outside what
        // the benchmarks measure.
        let a = Self::abs(self.pool.draw().clone());
        let b = Self::abs(self.pool.draw().clone());
        tc.assume(b != MultiSigned::from_i64(0));
        self.pool.add(a.div_ref(&b));
    }

    #[rule]
    fn bitand(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.bitand_ref(&b));
    }

    #[rule]
    fn bitxor(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        self.pool.add(a.bitxor_ref(&b));
    }

    #[rule]
    fn shl(&mut self, tc: TestCase) {
        let a = self.pool.draw().clone();
        let bits: usize = tc.draw(gs::integers::<usize>().max_value(256));
        self.pool.add(a.shl_ref(bits));
    }

    #[rule]
    fn shr(&mut self, tc: TestCase) {
        // As with `div`, the arithmetic-vs-other shift convention on negatives
        // differs between libraries; restrict to non-negative shiftees.
        let a = Self::abs(self.pool.draw().clone());
        let bits: usize = tc.draw(gs::integers::<usize>().max_value(256));
        self.pool.add(a.shr_ref(bits));
    }

    // --- in-place operators -----------------------------------------------

    #[rule]
    fn add_assign(&mut self, _tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        a.add_assign_ref(&b);
        self.pool.add(a);
    }

    #[rule]
    fn sub_assign(&mut self, _tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        a.sub_assign_ref(&b);
        self.pool.add(a);
    }

    #[rule]
    fn bitxor_assign(&mut self, _tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let b = self.pool.draw().clone();
        a.bitxor_assign_ref(&b);
        self.pool.add(a);
    }

    #[rule]
    fn add_assign_i64(&mut self, tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let v: i64 = tc.draw(gs::integers());
        a.add_assign_i64(v);
        self.pool.add(a);
    }

    #[rule]
    fn add_assign_i128(&mut self, tc: TestCase) {
        let mut a = self.pool.draw().clone();
        let v: i128 = tc.draw(gs::integers());
        a.add_assign_i128(v);
        self.pool.add(a);
    }

    // --- conversions / queries --------------------------------------------

    #[rule]
    fn check_to_i128(&mut self, _tc: TestCase) {
        let a = self.pool.draw();
        let _ = a.try_to_i128();
    }

    #[rule]
    fn check_magnitude(&mut self, _tc: TestCase) {
        // Construction cross-checks each library's magnitude against the rest.
        let a = self.pool.draw().clone();
        let _ = All::magnitude(a);
    }

    #[rule]
    fn parse_roundtrip(&mut self, _tc: TestCase) {
        let a = self.pool.draw().clone();
        let back = MultiSigned::parse(&a.to_string());
        assert_eq!(back, a, "decimal parse round-trip changed the value");
    }

    // --- comparison / hashing ---------------------------------------------

    #[rule]
    fn check_order(&mut self, _tc: TestCase) {
        let a = self.pool.draw();
        let b = self.pool.draw();
        let _ = a.cmp(b);
        let _ = a == b;
    }

    #[rule]
    fn check_hash(&mut self, _tc: TestCase) {
        let a = self.pool.draw();
        let mut h = DefaultHasher::new();
        a.hash(&mut h);
        let _ = h.finish();
    }
}

#[hegel::test(test_cases = 1000)]
fn signed_libraries_agree(tc: TestCase) {
    let mut machine = SignedMachine {
        pool: variables(&tc),
    };
    machine.pool.add(MultiSigned::from_i64(0));
    machine.pool.add(MultiSigned::from_i64(1));
    machine.pool.add(MultiSigned::from_i64(-1));
    hegel::stateful::run(machine, tc);
}
