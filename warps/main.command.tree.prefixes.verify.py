"""Verify retained runner observations; stdout is a normalized gate result.

This adapter does not rerun Cargo/Julia or authenticate their producer. Actual
commands, raw logs, counters and executable digests are in verification.final-runs.json.
Counts below count verifier assertions, not underlying Rust/Julia assertions.
"""
from pathlib import Path
import hashlib
import json
import re

ROOT = Path(__file__).resolve().parent.parent
OBS = ROOT / "warps/main.command.tree.prefixes.observations"
runs = json.loads((OBS / "verification.final-runs.json").read_text(encoding="utf-8"))
checks = []


def check(name, condition):
    if not condition:
        raise AssertionError(name)
    checks.append(name)


raw = (ROOT / runs["rust"]["log"]).read_bytes()
log = raw.decode("utf-16" if raw.startswith(b"\xff\xfe") else "utf-8-sig", errors="strict")
summary = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", log)
check("nonempty Rust run succeeded", bool(summary) and runs["rust"]["exit_code"] == 0)
check("Rust counters match retained summaries", all(
    sum(int(row[i]) for row in summary) == runs["rust"][key]
    for i, key in enumerate(["passed", "failed", "ignored"])))
check("Rust ordinary selected tests have no failure/ignore", runs["rust"]["passed"] > 0
      and runs["rust"]["failed"] == runs["rust"]["ignored"] == 0)
for name in [
    "roots_alias_counts_and_segment_exact_drilldown",
    "empty_terminal_missing_and_invalid_inputs",
    "configured_locations_separator_sources_and_override",
    "stdin_scope_duplicates_missing_and_overlapping_interpretations",
    "depth_scope_diagnostics_and_piped_output",
    "ending_selection_roundtrip_and_no_query_writes",
    "literal_segments_survive_display_normalization_and_stdin_depth",
    "tree_prefixes::tests::partial_walk_errors_and_human_rendering_remain_visible",
    "tree_prefixes::tests::examples_rank_occurrences_preserve_root_and_omit_stdin_suggestions",
]:
    check(f"executed Rust case: {name}", f"test {name} ... ok" in log)

expected = {"main.command.tree.prefixes.test.jl": 0, "runtests.tree.jl": 2,
            "main.command.tree.wildcard-current.test.jl": 0}
check("exact selected Julia suites", {r["suite"] for r in runs["julia"]} == set(expected))
for run in runs["julia"]:
    text = (ROOT / run["log"]).read_text(encoding="utf-8")
    actual = json.loads(re.search(r"PREFIX_COUNTS=(\{[^\n]+\})", text)[1])
    check(f"Julia {run['suite']} succeeded with matching counters", run["exit_code"] == 0
          and actual == run["counts"] and actual["passed"] > 0
          and actual["failed"] == actual["errors"] == 0)
    check(f"Julia {run['suite']} expected-broken policy", actual["broken"] == expected[run["suite"]])

comparisons = runs["legacy_compatibility"]["comparisons"]
check("six retained legacy comparisons", len(comparisons) == 6)
for comparison in comparisons:
    check("legacy byte identity: " + " ".join(comparison["argv"]),
          comparison["byte_identical"] and comparison["exit_code"] == 0)
check("installed bare/canonical/alias inventory equality", runs["installed"]["bare_and_aliases_identical"])
check("installed digest matches tested candidate", runs["installed"]["sha256"]
      == runs["legacy_compatibility"]["candidate_executable"]["sha256"])

archive = json.loads((OBS / "refinement-v2.previous-draft.json").read_text(encoding="utf-8"))
for name, digest in archive["protected_baseline_fingerprints"].items():
    check("accepted baseline preserved: " + name,
          "sha256:" + hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest)

print(json.dumps({"schema": "warp-external-result-v1", "kind": "test", "outcome": "passed",
                  "exit_code": 0, "tests": {"discovered": len(checks), "executed": len(checks),
                  "passed": len(checks), "failed": 0, "skipped": 0}}, indent=2))
