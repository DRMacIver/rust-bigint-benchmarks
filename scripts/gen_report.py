#!/usr/bin/env python3
"""Regenerate ../benchmark-report.md from criterion's JSON output.

Run the benches first, then this script:

    cargo bench --features gmp -- --warm-up-time 1 --measurement-time 2 --sample-size 100
    python3 scripts/gen_report.py

It reads target/criterion/**/new/estimates.json and writes benchmark-report.md:
one table per bench group, rows = size/value-class, columns = library, cells =
median wall-time, with the fastest library in each row in **bold**. Machine,
toolchain and library versions are detected automatically.

A hand-written "## Observations" section in an existing report is preserved.
"""
import json
import platform
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRIT = ROOT / "target" / "criterion"
OUT = ROOT / "benchmark-report.md"

BACKENDS = ["dashu", "ibig", "num", "malachite", "rug"]
VC = ["zero", "one_word", "two_word", "just_over_inline", "mid", "large"]
VC_ORDER = {k: i for i, k in enumerate(VC)}

TARGETS = {
    "primitive (bit-width sweep)": [
        "ubig_add", "ubig_sub", "ubig_mul", "ubig_div", "ubig_gcd", "ubig_gcd_ext",
        "ubig_to_hex", "ubig_to_dec", "ubig_from_hex", "ubig_from_dec", "ubig_pow",
        "ubig_modulo_mul", "ubig_modulo_pow",
    ],
    "small_int (small / inline-magnitude values)": [
        "ibig_from_i64", "ibig_from_i128", "ubig_from_u64", "ubig_from_u128", "ibig_try_into_i128",
        "ubig_add_by_class", "ubig_mul_by_class", "ibig_add_by_class", "ubig_add_mixed",
        "ubig_add_assign_by_class", "ibig_add_assign_by_class", "ubig_sub_assign_by_class",
        "ibig_sub_assign_by_class", "ubig_add_assign_heap_acc_small_rhs",
        "ibig_add_assign_heap_acc_small_rhs", "ibig_add_assign_i64_into_heap_acc",
        "ibig_add_assign_i128_into_heap_acc", "ubig_add_assign_u64_into_heap_acc",
        "ubig_add_assign_u128_into_heap_acc", "ubig_bitxor_assign_by_class",
        "ubig_eq", "ubig_cmp", "ubig_hash", "ubig_clone", "ibig_display_small", "ibig_from_str_small",
    ],
    "workload (generator/shrinker scenarios)": [
        "running_sum_and_compare", "running_sum_and_compare_small",
        "running_sum_and_compare_under_1kbit", "string_round_trip", "string_round_trip_under_1kbit",
        "bounded_arithmetic_mix", "bounded_arithmetic_mix_small", "bounded_arithmetic_mix_under_1kbit",
    ],
    "shrinker (property-based-testing shrinker operations)": [
        "ibig_clone", "choice_node_clone", "ibig_drop", "ibig_sub_magnitude", "ibig_clamp",
        "ibig_double_cmp", "ibig_from_const", "ubig_cmp_shrinker", "ibig_shr_descent",
        "shrinker_consider", "ubig_binary_search_step", "ibig_hashmap_keys", "from_index_full_search",
        "ubig_ref_add", "ubig_ref_sub", "ibig_boundary_sort", "ubig_min", "integer_choice_to_index",
        "nodes_sort_key_lex_cmp", "shrinker_descent_subtract",
    ],
}
SMALL_GROUPS = (
    set(TARGETS["small_int (small / inline-magnitude values)"])
    | set(TARGETS["workload (generator/shrinker scenarios)"])
    | set(TARGETS["shrinker (property-based-testing shrinker operations)"])
)


def fmt(ns):
    if ns < 1e3:
        return f"{ns:.1f} ns"
    if ns < 1e6:
        return f"{ns / 1e3:.2f} µs"
    if ns < 1e9:
        return f"{ns / 1e6:.2f} ms"
    return f"{ns / 1e9:.2f} s"


def part_key(p):
    if p.isdigit():
        return (0, int(p), "")
    if p in VC_ORDER:
        return (1, VC_ORDER[p], "")
    return (2, 0, p)


def pkey(param):
    return [part_key(p) for p in param.split("/")] if param else [(0, 0, "")]


def col_header(params):
    if params and all(p.split("/")[-1].isdigit() for p in params if p):
        return "size"
    if any(params) and all((p in VC_ORDER) for p in params if p):
        return "class"
    return "case"


def render_table(params):
    series = sorted({s for by in params.values() for s in by})
    cols = [b for b in BACKENDS if b in series] if set(series) <= set(BACKENDS) else series
    lines = [
        "| " + col_header(list(params)) + " | " + " | ".join(cols) + " |",
        "| " + " | ".join(["---"] * (len(cols) + 1)) + " |",
    ]
    for param in sorted(params, key=pkey):
        by = params[param]
        best = min((by[c] for c in cols if c in by), default=None)
        cells = []
        for c in cols:
            if c in by:
                cells.append(f"**{fmt(by[c])}**" if by[c] == best else fmt(by[c]))
            else:
                cells.append("—")
        lines.append("| " + (param or "—") + " | " + " | ".join(cells) + " |")
    return "\n".join(lines)


def detect_machine():
    try:
        cpu = subprocess.check_output(
            ["sysctl", "-n", "machdep.cpu.brand_string"], text=True
        ).strip()
        return f"{cpu}, {platform.platform()}"
    except Exception:
        try:
            for line in Path("/proc/cpuinfo").read_text().splitlines():
                if line.startswith("model name"):
                    return f"{line.split(':', 1)[1].strip()}, {platform.platform()}"
        except Exception:
            pass
        return platform.platform()


def detect_rustc():
    try:
        return subprocess.check_output(["rustc", "--version"], text=True).strip()
    except Exception:
        return "(unknown)"


def detect_versions():
    lock = ROOT / "Cargo.lock"
    want = ["dashu-int", "ibig", "num-bigint", "malachite-nz", "rug"]
    found, name = {}, None
    if lock.exists():
        for line in lock.read_text().splitlines():
            m = re.match(r'name = "(.+)"', line)
            if m:
                name = m.group(1)
            m = re.match(r'version = "(.+)"', line)
            if m and name in want:
                found[name] = m.group(1)
    return ", ".join(f"{k} {found[k]}" for k in want if k in found) or "(see Cargo.lock)"


def main():
    data = {}  # group -> param -> series -> median_ns
    for est in CRIT.rglob("new/estimates.json"):
        comps = list(est.relative_to(CRIT).parts[:-2])
        if not comps:
            continue
        group = comps[0]
        series = comps[1] if len(comps) > 1 else ""
        param = "/".join(comps[2:]) if len(comps) > 2 else ""
        try:
            med = json.loads(est.read_text())["median"]["point_estimate"]
        except Exception:
            continue
        data.setdefault(group, {}).setdefault(param, {})[series] = med

    if not data:
        raise SystemExit(f"no criterion data under {CRIT}; run `cargo bench` first")

    fastest = {b: 0 for b in BACKENDS}
    dvr = {"dashu": 0, "rug": 0, "tie": 0}
    small_dvr = {"dashu": 0, "rug": 0}
    for group, params in data.items():
        for by in params.values():
            present = {b: by[b] for b in BACKENDS if b in by}
            if not present:
                continue
            fastest[min(present, key=present.get)] += 1
            if "dashu" in present and "rug" in present:
                d, r = present["dashu"], present["rug"]
                dvr["dashu" if d < r else ("rug" if r < d else "tie")] += 1
                if group in SMALL_GROUPS and d != r:
                    small_dvr["dashu" if d < r else "rug"] += 1

    out = ["# dashu-int vs other big-integer libraries — benchmark results\n"]
    out.append(
        "Criterion benchmarks comparing `dashu-int` against `ibig`, `num-bigint`, "
        "`malachite` and `rug` (GNU GMP). Each bench body is written once, generic over a "
        "`Backend`, and run for every library.\n"
    )
    out.append(
        "> **These are machine-specific local numbers, not authoritative.** Re-run locally "
        "(`cargo bench --features gmp`) for anything load-bearing; CI is deliberately not used "
        "for timing.\n"
    )
    out.append("## Setup\n")
    out.append(f"- **Machine:** {detect_machine()}")
    out.append(f"- **Toolchain:** {detect_rustc()}")
    out.append(f"- **Libraries:** {detect_versions()}")
    out.append(
        "- **Criterion settings:** `--warm-up-time 1 --measurement-time 2 --sample-size 100`. "
        "The bit-width sweep runs to 10⁴ bits — enough to show the crossover where GMP-backed "
        "libraries pull ahead, without the very large sizes."
    )
    out.append(
        "- Each cell is the **median** wall-clock time; **bold** marks the fastest library in "
        "that row.\n"
    )
    out.append("## Summary\n")
    total = sum(fastest.values())
    out.append(
        f"- Fastest-library tally across {total} comparison cases: "
        + ", ".join(f"{b} {fastest[b]}" for b in BACKENDS)
        + "."
    )
    out.append(
        f"- dashu vs rug head-to-head (where both ran): dashu faster in {dvr['dashu']}, "
        f"rug faster in {dvr['rug']}" + (f", tied in {dvr['tie']}" if dvr["tie"] else "") + "."
    )
    out.append(
        f"- Restricted to the small-value benches: dashu faster than rug in {small_dvr['dashu']} "
        f"of {small_dvr['dashu'] + small_dvr['rug']} cases.\n"
    )

    # Preserve a hand-written Observations section across regenerations.
    if OUT.exists():
        m = re.search(r"(## Observations\n.*?)\n## ", OUT.read_text(), re.DOTALL)
        if m:
            out.append(m.group(1) + "\n")

    for target, groups in TARGETS.items():
        present = [g for g in groups if g in data]
        if not present:
            continue
        out.append(f"## {target}\n")
        for g in present:
            out.append(f"### `{g}`\n")
            out.append(render_table(data[g]))
            out.append("")

    OUT.write_text("\n".join(out) + "\n")
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
