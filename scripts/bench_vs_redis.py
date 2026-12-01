#!/usr/bin/env python3
"""Compare rustcache and Redis over the network with redis-benchmark.

Starts a throwaway redis-server and rustcache on spare ports, runs the same
redis-benchmark load against both, and prints a Markdown table of medians.

    scripts/bench_vs_redis.py                       # builds target/release/rustcache
    RUSTCACHE_BIN=./rustcache scripts/bench_vs_redis.py
    RUNS=5 N=200000 scripts/bench_vs_redis.py

Needs redis-server and redis-benchmark on PATH. Numbers are only comparable
within one run on one machine.
"""

import csv
import io
import os
import platform
import socket
import statistics
import subprocess
import sys
import time

N = int(os.environ.get("N", 100_000))
CLIENTS = int(os.environ.get("C", 50))
RUNS = int(os.environ.get("RUNS", 3))
PIPELINES = [1, 16]
TESTS = "ping_inline,ping_mbulk,set,get,incr,lpush,rpush,lpop,rpop,sadd,hset,mset"
REDIS_PORT, RUSTCACHE_PORT = 6390, 6391


def wait_for_port(port, proc, name):
    for _ in range(100):
        if proc.poll() is not None:
            sys.exit(f"{name} exited early (port {port} in use?)")
        try:
            socket.create_connection(("127.0.0.1", port), timeout=0.2).close()
            return
        except OSError:
            time.sleep(0.1)
    sys.exit(f"{name} did not start on port {port}")


def bench(port, pipeline):
    """One redis-benchmark run -> {test: requests/sec}."""
    out = subprocess.run(
        # scale requests with pipeline depth so fast runs still last long enough to time
        ["redis-benchmark", "-p", str(port), "-n", str(N * pipeline), "-c", str(CLIENTS),
         "-P", str(pipeline), "-t", TESTS, "--csv"],
        capture_output=True, text=True, check=True,
    ).stdout
    rows = csv.reader(io.StringIO(out))
    return {r[0]: float(r[1]) for r in rows if r and r[0] != "test"}


def main():
    bin_path = os.environ.get("RUSTCACHE_BIN")
    if not bin_path:
        subprocess.run(["cargo", "build", "--release", "--locked", "-q"], check=True)
        bin_path = "target/release/rustcache"

    procs = {
        "redis": subprocess.Popen(
            ["redis-server", "--port", str(REDIS_PORT), "--save", "", "--appendonly", "no"],
            stdout=subprocess.DEVNULL),
        "rustcache": subprocess.Popen(
            [bin_path, "--port", str(RUSTCACHE_PORT), "--metrics-port", "9391",
             "--log-level", "error"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL),
    }
    ports = {"redis": REDIS_PORT, "rustcache": RUSTCACHE_PORT}
    try:
        for name, proc in procs.items():
            wait_for_port(ports[name], proc, name)

        redis_version = subprocess.run(["redis-server", "--version"], capture_output=True,
                                       text=True).stdout.split()[2].removeprefix("v=")
        print(f"<!-- {platform.machine()} {platform.platform()}, redis {redis_version}, "
              f"N={N} (x pipeline) clients={CLIENTS} runs={RUNS} (median) -->")

        for pipeline in PIPELINES:
            results = {name: {} for name in procs}
            for _ in range(RUNS):
                for name in procs:  # alternate servers so drift hits both equally
                    for test, rps in bench(ports[name], pipeline).items():
                        results[name].setdefault(test, []).append(rps)

            print(f"\n### Pipeline {pipeline}\n")
            print("| Command | Redis req/s | rustcache req/s | rustcache / Redis |")
            print("|---|---:|---:|---:|")
            for test in results["redis"]:
                r = statistics.median(results["redis"][test])
                c = statistics.median(results["rustcache"].get(test, [0]))
                print(f"| {test} | {r:,.0f} | {c:,.0f} | {c / r:.2f}x |")
    finally:
        for proc in procs.values():
            proc.terminate()
            proc.wait()


if __name__ == "__main__":
    main()
