"""Run real concurrent deterministic workers through the opt-in Watch board CLI."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import platform
import random
import subprocess
import sys
import tempfile
import time

import benchmark


def board(watch, root, *args, confirm=False):
    command = [str(watch), "board", *map(str, args), "-d", str(root), "--json"]
    if confirm:
        command.append("--confirm")
    return json.loads(subprocess.run(command, text=True, capture_output=True, timeout=30,
                                     check=True).stdout)


def ids(batch):
    traces = []
    for item in batch:
        benchmark.check(set(item) == {"trace_ids"} and len(item["trace_ids"]) == 1, "invalid notification")
        traces.extend(item["trace_ids"])
    return traces


def read_event(root, inbox, trace):
    path = root / inbox / (trace.rsplit(".", 1)[1] + ".md")
    _, encoded = path.read_text("utf8").split("\nboard.event = ", 1)
    event = json.loads(encoded)
    benchmark.check(event["trace_id"] == trace, "event mismatched notification")
    return event


def worker(watch, root, node, inbox):
    trace, = ids(board(watch, root, "drain", node, confirm=True))
    event = read_event(root, inbox, trace)
    job = json.loads(event["body"])
    answer = sum(i * i for i in range(job["first"], job["first"] + job["length"]))
    path = f"evidence-{job['task']}.json"
    with (root / path).open("x") as f:
        json.dump({"task": job["task"], "output": answer}, f)
    return board(watch, root, "reply", trace, "--attempt", 1, "--body", str(answer),
                 "--evidence", path, confirm=True)["trace_id"]


def run_worker(watch, root, node, inbox):
    command = [sys.executable, "-B", str(Path(__file__).resolve()), "worker",
               str(watch), str(root), node, inbox]
    proc = subprocess.run(command, text=True, capture_output=True, timeout=60)
    benchmark.check(proc.returncode == 0, proc.stderr)
    return json.loads(proc.stdout)


def cycle(watch, root, n):
    start = time.perf_counter_ns()
    board(watch, root, "create", "fanout", confirm=True)
    manager = "root.manager"
    manager_inbox = board(watch, root, "add-node", "manager", "--parent", "root", confirm=True)["inbox"]
    nodes = []
    for i in range(n):
        name = f"w{i}"
        route = board(watch, root, "add-node", name, "--parent", manager, confirm=True)
        nodes.append((f"{manager}.{name}", route["inbox"]))
    setup_ms = benchmark.elapsed(start)

    start = time.perf_counter_ns()
    top = board(watch, root, "assign", "--from", "root", "--to", manager, "--task", "batch",
                "--attempt", 1, "--body", str(n), confirm=True)["trace_id"]
    benchmark.check(ids(board(watch, root, "drain", manager, confirm=True)) == [top], "manager routing failed")
    for i, (node, _) in enumerate(nodes):
        board(watch, root, "assign", "--from", manager, "--to", node, "--task", f"sum-{i}",
              "--attempt", 1, "--body", json.dumps(benchmark.task_input(i)), confirm=True)
    with ThreadPoolExecutor(max_workers=min(4, n)) as pool:
        workers = [pool.submit(run_worker, watch, root, node, inbox) for node, inbox in nodes]
        reported = {future.result() for future in workers}
    notifications = board(watch, root, "drain", manager, confirm=True)
    benchmark.check(set(ids(notifications)) == reported and len(reported) == n, "wrong result set")
    replay_start = time.perf_counter_ns()
    replay = board(watch, root, "replay", manager, "--sequence", 2)
    replay_ms = benchmark.elapsed(replay_start)
    benchmark.check(replay == notifications, "manager replay mismatch")

    outputs = {}
    for trace in ids(replay):
        result = read_event(root, manager_inbox, trace)
        evidence, = result["evidence"]
        observed = json.loads((root / evidence).read_text("utf8"))
        i = observed["task"]
        benchmark.check(observed["output"] == benchmark.expected(i) == int(result["body"]), "incorrect worker output")
        benchmark.check(i not in outputs, "duplicate result")
        outputs[i] = observed["output"]
        board(watch, root, "review", trace, "--decision", "accepted", "--reason",
              "Independent sum-of-squares check passed", confirm=True)
    benchmark.check(sorted(outputs) == list(range(n)), "missing work")
    summary = "summary.json"
    (root / summary).write_text(json.dumps(outputs, sort_keys=True))
    result = board(watch, root, "reply", top, "--attempt", 1, "--body", str(sum(outputs.values())),
                   "--evidence", summary, confirm=True)["trace_id"]
    benchmark.check(ids(board(watch, root, "drain", "root", confirm=True)) == [result], "wrong roll-up")
    board(watch, root, "review", result, "--decision", "accepted", "--reason",
          f"All {n} branch outputs verified", confirm=True)
    view = board(watch, root, "show")
    benchmark.check(not view["findings"] and len(view["tasks"]) == n + 1
                    and all(row["state"] == "accepted" for row in view["tasks"]), "incorrect final board state")
    return {"branches": n, "board": view["id"], "worker_processes": len(workers),
            "max_parallel_workers": min(4, n), "accepted_results": len(view["tasks"]),
            "worker_outputs": [outputs[i] for i in sorted(outputs)],
            "setup_ms": setup_ms, "work_and_inspection_ms": benchmark.elapsed(start),
            "manager_replay_ms": replay_ms}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--watch", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    watch = args.watch.resolve(strict=True)
    with args.out.open("x", encoding="utf8") as out:
        report = {"schema": "watch-board-fanout-v1", "watch": benchmark.provenance(watch),
                  "fixture_sha256": benchmark.provenance(Path(__file__))["sha256"],
                  "workload_sha256": benchmark.provenance(benchmark.SCRIPT)["sha256"],
                  "platform": platform.platform(), "runs": []}
        order = list(benchmark.SCALES) * 3
        random.Random(3516).shuffle(order)
        for n in order:
            with tempfile.TemporaryDirectory() as root:
                report["runs"].append(cycle(watch, Path(root), n))
        benchmark.check(report["watch"] == benchmark.provenance(watch), "tested binary changed")
        json.dump(report, out, indent=2)
        out.write("\n")
    print(f"Verified {len(order)} real boards and {sum(order)} specialist results")


if __name__ == "__main__":
    if sys.argv[1:2] == ["worker"]:
        print(json.dumps(worker(Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], sys.argv[5])))
    else:
        main()
