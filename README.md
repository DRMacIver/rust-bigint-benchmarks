# rust-bigint-benchmarks

Criterion benchmarks comparing [`dashu-int`](https://crates.io/crates/dashu-int)
against other Rust big-integer libraries. Each bench body is written once,
generic over a `Backend`, and run for every library, with the backend name as a
`BenchmarkId` dimension — so a single run reports all libraries side-by-side in
one group.

These benchmarks were originally written for, but not merged into, the
[dashu](https://github.com/cmpute/dashu) repository; they live here as a
standalone project. The crate needs a fairly recent toolchain (malachite needs
Rust 1.90).

## Libraries

| Library                                          | Version | Notes                                          |
| -------                                          | ------- | -----                                          |
| [dashu-int](https://crates.io/crates/dashu-int)  | 0.4     | The library under test. Pure Rust, no_std      |
| [ibig](https://crates.io/crates/ibig)            | 0.3     | Pure Rust, no_std. dashu-int's ancestor        |
| [num-bigint](https://crates.io/crates/num-bigint)| 0.4     | Pure Rust. The de-facto standard               |
| [malachite](https://crates.io/crates/malachite)  | 0.9     | Pure Rust, LGPL, derived from GMP and FLINT    |
| [rug](https://crates.io/crates/rug)              | 1.30    | Links [GMP](https://gmplib.org/); `gmp` feature |

The pure-Rust backends (dashu, ibig, num-bigint, malachite) are always built.
rug is added under the `gmp` feature, which needs the GMP toolchain.

## Benchmarks

| Bench       | What it covers                                                                 |
| -----       | -------------                                                                  |
| `primitive` | Bit-width sweep (10^1..10^4 bits): add/sub/mul/div, gcd, pow, radix, modular   |
| `small_int` | Small / inline-magnitude values (≤ 128 bits) the bit-width sweep under-covers  |
| `workload`  | Generator/shrinker-style scenarios: running sums, string round-trips, op mixes |
| `shrinker`  | The bigint operations a property-based-testing shrinker performs               |

The `workload` and `shrinker` shapes were drawn from profiling
[hegel-rust](https://github.com/hegeldev/hegel-rust) but are written to stand on
their own.

The `primitive` `ubig_modulo_*` benches measure each library's plain
multiply-then-reduce and native modpow (nothing precomputed), for a
like-for-like comparison.

A sample run of the full suite (Apple M2 Max) is written up in
[`benchmark-report.md`](benchmark-report.md); regenerate it with
`scripts/gen_report.py` after a run (see the script header).

## Tests

[`tests/stateful.rs`](tests/stateful.rs) is a differential test built on the
same traits as the benchmarks. A `MultiUnsigned` / `MultiSigned` value holds the
same integer in *every* library at once; each trait operation is applied to all
of them and the results are cross-checked, so any divergence panics with a
shrinkable counterexample. Two [hegel](https://github.com/hegeldev/hegel-rust)
state machines build up a pool of these values and drive them through every
operation the benchmarks measure.

```sh
cargo test                  # pure-Rust libraries
cargo test --features gmp   # include rug (GMP)
```

## Usage

```sh
# All pure-Rust backends (no toolchain needed):
cargo bench

# A single bench, quickly:
cargo bench --bench small_int -- --quick

# Include the rug (GMP) backend (needs the GMP toolchain):
cargo bench --features gmp

# Smoke test only — build and run each bench once, no measurement:
cargo bench -- --test
```

## License

All code in this repository is [MIT](LICENSE-MIT) licensed (© David R. MacIver).

Note: the optional `gmp` feature links against [GMP](https://gmplib.org/), which
is licensed under the LGPL (v3) / GPL (v2). Building with `--features gmp` therefore
produces a binary that, taken as a whole, must be used and distributed under the
LGPL. The default build does not enable `gmp` and links nothing under the LGPL —
only the MIT terms apply to the code itself.
