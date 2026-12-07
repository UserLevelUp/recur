"""Opt-in, local Watch transport comparison for main.command.watch.board.

Run: python benchmark.py run --watch <recur-watch executable> --out <new JSON file>
Check: python benchmark.py validate <JSON file>
"""

import argparse
from collections import Counter, defaultdict
from datetime import datetime, timezone
import hashlib
from itertools import product
import json
import math
import os
from pathlib import Path
import platform
import random
import shutil
import statistics
import subprocess
import sys
import tempfile
import time


LAYOUTS = ("direct", "shared", "dedicated")
SCENARIOS = ("clean", "noise", "restart")
SCALES = (1, 4, 16)
REPETITIONS = 3
NOISE_FILES = 128
PROCESS_TIMEOUT = 20
CASE_TIMEOUT = 180
STAGES = ("assign", "delegate", "result", "report")
SCRIPT = Path(__file__).resolve()
CRASH_EXIT = 86


def check(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def task_input(index):
    return {"task": index, "attempt": 1, "first": 7 * index, "length": 17}


def expected(index):
    # Closed-form oracle, independent of the worker's summation loop.
    tri = lambda n: n * (n + 1) * (2 * n + 1) // 6
    return tri(7 * index + 16) - tri(7 * index - 1)


def worker():
    job = json.load(sys.stdin)
    first, length = job["first"], job["length"]
    output = sum(i * i for i in range(first, first + length))
    print(json.dumps({"task": job["task"], "attempt": job["attempt"], "output": output}))


def elapsed(start):
    return round((time.perf_counter_ns() - start) / 1_000_000, 4)


def provenance(binary):
    return {"filename": binary.name, "sha256": digest(binary.read_bytes())}


def register_counts():
    return {key: 0 for key in ("watch", "worker", "recovery")}


class Fixture:
    def __init__(self, root, watch, layout, scenario, n):
        self.root, self.watch, self.layout, self.scenario = root, watch, layout, scenario
        self.started = time.perf_counter_ns()
        self.nodes = ["root", "root.manager"] + [f"root.manager.w{i}" for i in range(n)]
        self.direct = defaultdict(list)
        self.published = {}
        self.received = Counter()
        self.accepted = {}
        self.samples = defaultdict(list)
        self.calls = register_counts()
        self.publication_bytes = 0
        self.restarts = 0

    def invoke(self, argv, kind, data=None, exit_code=0):
        self.calls[kind] += 1
        budget = min(PROCESS_TIMEOUT, CASE_TIMEOUT - elapsed(self.started) / 1000)
        if budget <= 0:
            raise TimeoutError("case wall-time budget exceeded")
        proc = subprocess.run(argv, input=data, text=True, capture_output=True, timeout=budget)
        check(proc.returncode == exit_code, f"{argv[1:4]} exit {proc.returncode}: {proc.stderr}")
        return json.loads(proc.stdout) if proc.stdout.strip() else None

    def topic(self, args):
        return [str(self.watch), "topic", *args, "-d", str(self.root), "--json"]

    def inbox(self, node):
        return self.root / "inboxes" / ("shared" if self.layout == "shared" else node)

    def setup(self):
        for node in self.nodes:
            path = self.inbox(node)
            path.mkdir(parents=True, exist_ok=True)
            if self.layout != "direct":
                prefix = f"watch.bbench.{node}.inbox"
                self.invoke(self.topic(["create", node, "--filter", prefix + ".**",
                                        "--eventness-dir", str(path.relative_to(self.root)),
                                        "--confirm"]), "watch")
                self.invoke(self.topic(["subscribe", node, "--id", node, "--confirm"]), "watch")
        if self.scenario == "noise":
            path = self.inbox("root") if self.layout == "shared" else self.root / "unrelated"
            path.mkdir(exist_ok=True)
            for i in range(NOISE_FILES):
                (path / f"note-{i}.md").write_bytes(b"x" * 256)

    def publish(self, node, stage, payload):
        trace = f"watch.bbench.{node}.inbox.{stage}.t{payload['task']}"
        body = f"publish: {trace}\n{json.dumps(payload, sort_keys=True)}\n".encode()
        with (self.inbox(node) / (trace + ".md")).open("xb") as f:
            f.write(body)
        self.published[trace] = time.perf_counter_ns()
        self.publication_bytes += len(body)
        if self.layout == "direct":
            self.direct[node].append({"trace_ids": [trace]})

    def drain(self, node, lose_response=False):
        args = ["drain", node, "--id", node, "--max-events", "100", "--confirm"]
        if lose_response:
            # A separate process takes delivery and dies before processing its response.
            receipt = self.root / "direct-recovery.json"
            interruption = {"direct": self.layout == "direct", "receipt": str(receipt),
                            "batch": self.direct.pop(node, []), "command": self.topic(args)}
            if self.layout != "direct":
                self.calls["watch"] += 1  # Executed by the interrupted process.
            self.invoke([sys.executable, str(SCRIPT), "interrupt"], "recovery",
                        json.dumps(interruption), exit_code=CRASH_EXIT)
            self.restarts += 1
            start = time.perf_counter_ns()
            if self.layout == "direct":
                batch = self.invoke([sys.executable, str(SCRIPT), "restore", str(receipt)], "recovery")
            else:
                batch = self.invoke(self.topic(["replay", node, "--id", node, "--sequence", "1"]), "watch")
            self.samples["replay_ms"].append(elapsed(start))
        elif self.layout == "direct":
            batch = self.direct.pop(node, [])
        else:
            batch = self.invoke(self.topic(args), "watch")
        payloads = []
        for item in batch:
            check(set(item) == {"trace_ids"} and len(item["trace_ids"]) == 1, "invalid notification")
            trace = item["trace_ids"][0]
            check(trace.startswith(f"watch.bbench.{node}.inbox."), "foreign notification")
            self.received[trace] += 1
            self.samples["publish_to_observe_ms"].append(elapsed(self.published[trace]))
            file = self.inbox(node) / (trace + ".md")
            declaration, body = file.read_text("utf8").splitlines()
            check(declaration == f"publish: {trace}", "producer mismatch")
            payloads.append(json.loads(body))
        return payloads

    def run(self, n):
        self.setup()
        setup_ms = elapsed(self.started)
        start = time.perf_counter_ns()
        for i in range(n):
            self.publish("root.manager", "assign", task_input(i))
        for job in self.drain("root.manager"):
            self.publish(f"root.manager.w{job['task']}", "delegate", job)
        jobs_done = []
        for i in range(n):
            job, = self.drain(f"root.manager.w{i}")
            check(job == task_input(i), "worker received incorrect task")
            result = self.invoke([sys.executable, str(SCRIPT), "worker"], "worker", json.dumps(job))
            jobs_done.append(result["task"])
            self.publish("root.manager", "result", result)
        for result in self.drain("root.manager"):
            check(result["attempt"] == 1 and result["output"] == expected(result["task"]),
                  "manager rejected output")
            self.publish("root", "report", result)
        for result in self.drain("root", lose_response=self.scenario == "restart"):
            i = result["task"]
            check(result == {"task": i, "attempt": 1, "output": expected(i)}, "review rejected output")
            check(i not in self.accepted, "duplicate acceptance")
            self.accepted[i] = result["output"]
            trace = f"watch.bbench.root.manager.inbox.assign.t{i}"
            self.samples["publish_to_accepted_ms"].append(elapsed(self.published[trace]))
        work_ms = elapsed(start)
        for node in self.nodes:
            start = time.perf_counter_ns()
            check(not self.drain(node), "idle receiver had pending work")
            self.samples["empty_drain_ms"].append(elapsed(start))
        return {"status": "passed", "setup_ms": setup_ms, "work_ms": work_ms,
                "end_to_end_ms": elapsed(self.started), "samples": dict(self.samples),
                "accepted_tasks": sorted(self.accepted), "worker_invocations": jobs_done,
                "completed_outputs": [self.accepted[i] for i in sorted(self.accepted)],
                "unique_observed": len(self.received), "duplicate_observations": self.received.total() - len(self.received),
                "restarts": self.restarts, "manual_interventions": 0, "processes": self.calls,
                "producer_bytes_written": self.publication_bytes,
                "noise_bytes_written": NOISE_FILES * 256 if self.scenario == "noise" else 0}


def interrupt():
    settings = json.load(sys.stdin)
    if settings["direct"]:
        with open(settings["receipt"], "x", encoding="utf8") as file:
            json.dump(settings["batch"], file)
            file.flush()
            os.fsync(file.fileno())
    else:
        proc = subprocess.run(settings["command"], capture_output=True, timeout=PROCESS_TIMEOUT)
        check(proc.returncode == 0, proc.stderr.decode(errors="replace"))
        check(bool(json.loads(proc.stdout)), "expected committed delivery before interruption")
    os._exit(CRASH_EXIT)


def validate(report):
    check(report["schema"] == "watch-board-benchmark-v1", "unknown benchmark schema")
    check(len(report["watch"]["sha256"]) == 64 and len(report["fixture_sha256"]) == 64,
          "missing fingerprints")
    cells = set(product(range(REPETITIONS), SCALES, SCENARIOS, LAYOUTS))
    remaining = set(cells)
    payload_sizes = defaultdict(set)
    for row in report["runs"]:
        rep, n, scenario, layout = (row[k] for k in ("repeat", "branches", "scenario", "layout"))
        cell = (rep, n, scenario, layout)
        check(cell in remaining, f"duplicate or unexpected cell {cell}")
        remaining.remove(cell)
        check(row["status"] == "passed", f"failed or censored cell {cell}")
        tasks = list(range(n))
        check(row["accepted_tasks"] == tasks and sorted(row["worker_invocations"]) == tasks,
              "missing or repeated work")
        check(row["completed_outputs"] == [expected(i) for i in tasks], "incorrect accepted outputs")
        check(row["unique_observed"] == 4 * n and row["duplicate_observations"] == 0,
              "missing or repeated observations")
        check(row["restarts"] == int(scenario == "restart") and row["manual_interventions"] == 0,
              "wrong recovery counts")
        check(row["processes"]["worker"] == n and ((row["processes"]["watch"] > 0) == (layout != "direct")),
              "unexpected worker or transport process counts")
        check(row["noise_bytes_written"] == (NOISE_FILES * 256 if scenario == "noise" else 0),
              "incorrect noise workload")
        check(row["producer_bytes_written"] > 0, "missing producer bytes")
        payload_sizes[n].add(row["producer_bytes_written"])
        for key, count in [("publish_to_observe_ms", 4 * n), ("publish_to_accepted_ms", n),
                           ("empty_drain_ms", n + 2), ("replay_ms", int(scenario == "restart"))]:
            values = row["samples"].get(key, [])
            check(len(values) == count and all(math.isfinite(x) and x >= 0 for x in values),
                  f"incomplete {key} measurements")
        check(all(math.isfinite(row[key]) and row[key] >= 0 for key in ("setup_ms", "work_ms", "end_to_end_ms")),
              "invalid case timings")
    check(not remaining, f"missing {len(remaining)} workload cells")
    check(all(len(sizes) == 1 for sizes in payload_sizes.values()), "layouts received different payload sizes")
    return len(cells)


def describe(values):
    result = {"count": len(values), "median_ms": round(statistics.median(values), 4),
              "min_ms": min(values), "max_ms": max(values)}
    if len(values) >= 100:
        result["p95_ms"] = sorted(values)[math.ceil(0.95 * len(values)) - 1]
    return result


def summaries(report):
    groups = defaultdict(lambda: defaultdict(list))
    for row in report["runs"]:
        if row["status"] == "passed":
            group = groups[(row["branches"], row["scenario"], row["layout"])]
            for key, values in row["samples"].items():
                group[key].extend(values)
            for key in ("work_ms", "setup_ms", "end_to_end_ms"):
                group[key].append(row[key])
    return [{"branches": n, "scenario": scenario, "layout": layout,
             "metrics": {key: describe(values) for key, values in group.items()}}
            for (n, scenario, layout), group in sorted(groups.items())]


def run_benchmark(watch, out):
    watch = watch.resolve(strict=True)
    out = out.resolve()
    out.parent.mkdir(parents=True, exist_ok=True)
    # Reserve the output before running so an earlier observation cannot be replaced.
    with out.open("x", encoding="utf8") as file:
        json.dump({"status": "started"}, file)
    with tempfile.TemporaryDirectory(prefix="recur-board-bench-") as tmp:
        temp = Path(tmp)
        pinned = temp / watch.name
        shutil.copy2(watch, pinned)
        report = {"schema": "watch-board-benchmark-v1", "started_utc": datetime.now(timezone.utc).isoformat(),
                  "watch": provenance(pinned), "fixture_sha256": provenance(SCRIPT)["sha256"],
                  "python": sys.version, "platform": platform.platform(), "architecture": platform.machine(),
                  "fixture": "serial deterministic sum-of-squares workers and closed-form review",
                  "transport": "manual direct handoff, native topic shared inbox, native topic dedicated inboxes",
                  "branches": SCALES, "repetitions": REPETITIONS, "timeout_seconds": PROCESS_TIMEOUT,
                  "case_timeout_seconds": CASE_TIMEOUT, "shuffle_seed": 3516,
                  "noise_files": NOISE_FILES, "noise_bytes_each": 256,
                  "restart_boundary": "response lost after root delivery persisted, before root review",
                  "io_scope": "producer and unrelated-file payload writes in bytes; OS read/write counts unavailable",
                  "tokens_per_accepted_task": None, "runs": []}
        rng = random.Random(report["shuffle_seed"])
        for rep in range(REPETITIONS):
            cells = list(product(SCALES, SCENARIOS, LAYOUTS))
            rng.shuffle(cells)
            for n, scenario, layout in cells:
                with tempfile.TemporaryDirectory(dir=temp) as root:
                    fixture = Fixture(Path(root), pinned, layout, scenario, n)
                    try:
                        row = fixture.run(n)
                    except (OSError, subprocess.TimeoutExpired, ValueError) as exc:
                        row = {"status": "failed", "censored": True, "details": str(exc),
                               "processes": fixture.calls, "accepted_tasks": sorted(fixture.accepted)}
                    report["runs"].append(dict(row, repeat=rep, branches=n, scenario=scenario, layout=layout))
        report["summaries"] = summaries(report)
        out.write_text(json.dumps(report, separators=(",", ":"), allow_nan=False) + "\n", encoding="utf8")
    print(f"Validated {validate(report)} workload cells in {out}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="mode", required=True)
    run = commands.add_parser("run", help="run the full opt-in comparison")
    run.add_argument("--watch", required=True, type=Path)
    run.add_argument("--out", required=True, type=Path)
    verify = commands.add_parser("validate", help="verify a retained comparison")
    verify.add_argument("report", type=Path)
    args = parser.parse_args()
    if args.mode == "run":
        run_benchmark(args.watch, args.out)
    else:
        report = json.loads(args.report.read_text("utf8"))
        print(f"Validated {validate(report)} workload cells")
        check(report["summaries"] == summaries(report), "derived summary mismatch")


if __name__ == "__main__":
    if sys.argv[1:] == ["worker"]:
        worker()
    elif sys.argv[1:] == ["interrupt"]:
        interrupt()
    elif sys.argv[1:2] == ["restore"]:
        print(Path(sys.argv[2]).read_text("utf8"))
    else:
        main()
