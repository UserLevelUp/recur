"""Verify a retained Watch benchmark matrix and exercise the verifier's failure paths."""

import argparse
from copy import deepcopy
import json
from pathlib import Path
import unittest

import benchmark
import fanout


class BenchmarkEvidence(unittest.TestCase):
    def test_complete_matrix_with_known_outputs(self):
        self.assertEqual(benchmark.validate(self.report), 81)

    def test_statistics_recomputed_from_raw_samples(self):
        self.assertEqual(self.report["summaries"], benchmark.summaries(self.report))

    def test_fixture_fingerprint(self):
        self.assertEqual(self.report["fixture_sha256"], benchmark.provenance(benchmark.SCRIPT)["sha256"])

    def test_watch_fingerprint(self):
        self.assertEqual(self.report["watch"]["sha256"], benchmark.provenance(self.watch)["sha256"])

    def test_reject_missing_cell(self):
        report = deepcopy(self.report)
        report["runs"].pop()
        with self.assertRaisesRegex(ValueError, "missing 1 workload"):
            benchmark.validate(report)

    def test_reject_duplicate_cell(self):
        report = deepcopy(self.report)
        report["runs"].append(report["runs"][0])
        with self.assertRaisesRegex(ValueError, "duplicate or unexpected"):
            benchmark.validate(report)

    def test_reject_wrong_answer(self):
        report = deepcopy(self.report)
        report["runs"][0]["completed_outputs"][0] += 1
        with self.assertRaisesRegex(ValueError, "incorrect accepted outputs"):
            benchmark.validate(report)

    def test_reject_duplicate_execution(self):
        report = deepcopy(self.report)
        report["runs"][0]["worker_invocations"].append(0)
        with self.assertRaisesRegex(ValueError, "missing or repeated work"):
            benchmark.validate(report)

    def test_reject_unequal_inputs(self):
        report = deepcopy(self.report)
        report["runs"][0]["producer_bytes_written"] += 1
        with self.assertRaisesRegex(ValueError, "different payload sizes"):
            benchmark.validate(report)

    def test_reject_incomplete_measurements(self):
        report = deepcopy(self.report)
        report["runs"][0]["samples"]["publish_to_observe_ms"].pop()
        with self.assertRaisesRegex(ValueError, "incomplete publish_to_observe"):
            benchmark.validate(report)

    def test_reject_censored_run(self):
        report = deepcopy(self.report)
        report["runs"][0]["status"] = "failed"
        with self.assertRaisesRegex(ValueError, "failed or censored"):
            benchmark.validate(report)

    def test_require_restart(self):
        report = deepcopy(self.report)
        restart = next(row for row in report["runs"] if row["scenario"] == "restart")
        restart["restarts"] = 0
        with self.assertRaisesRegex(ValueError, "wrong recovery counts"):
            benchmark.validate(report)


class BoardFanoutEvidence(unittest.TestCase):
    def test_independent_boards_and_repetitions(self):
        runs = self.report["runs"]
        self.assertEqual(sorted(row["branches"] for row in runs), sorted(benchmark.SCALES * 3))
        self.assertEqual(len({row["board"] for row in runs}), len(runs))

    def test_specialists_and_reviewed_results(self):
        for row in self.report["runs"]:
            branches = row["branches"]
            self.assertEqual(row["worker_processes"], branches)
            self.assertEqual(row["accepted_results"], branches + 1)
            self.assertEqual(row["worker_outputs"], [benchmark.expected(i) for i in range(branches)])

    def test_fanout_and_workload_fingerprints(self):
        self.assertEqual(self.report["fixture_sha256"], benchmark.provenance(Path(fanout.__file__))["sha256"])
        self.assertEqual(self.report["workload_sha256"], benchmark.provenance(benchmark.SCRIPT)["sha256"])
        self.assertEqual(self.report["watch"]["sha256"], benchmark.provenance(self.watch)["sha256"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("--watch", required=True, type=Path)
    parser.add_argument("--fanout", type=Path, help="also verify the real board fanout run")
    args = parser.parse_args()
    BenchmarkEvidence.report = json.loads(args.report.read_text("utf8"))
    BenchmarkEvidence.watch = args.watch
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(BenchmarkEvidence)
    if args.fanout:
        BoardFanoutEvidence.report = json.loads(args.fanout.read_text("utf8"))
        BoardFanoutEvidence.watch = args.watch
        suite.addTests(unittest.defaultTestLoader.loadTestsFromTestCase(BoardFanoutEvidence))
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    raise SystemExit(0 if result.wasSuccessful() else 1)
