#!/usr/bin/env python3
"""Tests for scripts/perf_gate.py: a strict run must never pass on a partial
measurement. Run: python3 -m unittest discover -s scripts -p 'test_*.py'"""
import copy
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import perf_gate  # noqa: E402

SCENARIOS = ("scroll", "dashboard", "glass", "app")
BACKENDS = ("gpui-pre", "gpui-fast")


def rec(scenario, backend, stack, run, work=1.0, cpu=2.0, mem=100.0, idle_cpu=0.05, churn=True):
    r = {
        "scenario": scenario, "backend": backend, "stack": stack, "run": run,
        "work_ms": {"p50": work},
        "process": {"cpu_ms_per_frame": cpu, "cpu_percent": idle_cpu},
        "memory": {"total_mb": mem},
    }
    if scenario == "glass-churn" and stack == "prism":
        r["release"] = {"observed": churn, "ms": 12.0}
    return r


def run_set(runs=3, scale=1.0, scenarios=SCENARIOS, backends=BACKENDS):
    """A complete measurement: PRISM at `scale` x Kit for every case."""
    out = []
    names = list(scenarios) + ["idle", "glass-churn"]
    for backend in backends:
        for name in names:
            for run in range(runs):
                out.append(rec(name, backend, "kit", run))
                out.append(rec(name, backend, "prism", run, work=scale, cpu=2.0 * scale,
                               mem=100.0 * scale))
    return out


def gate(current, reference, strict=True, min_runs=3):
    rows, ok = perf_gate.evaluate(current, reference, min_runs, strict)
    return rows, ok


def statuses(rows):
    return {row[-1] for row in rows}


class CompleteRun(unittest.TestCase):
    def test_complete_matching_run_passes_strict(self):
        rows, ok = gate(run_set(), run_set())
        self.assertTrue(ok, rows)
        self.assertEqual(statuses(rows), {"ok"})

    def test_regression_still_fails(self):
        rows, ok = gate(run_set(scale=1.5), run_set())
        self.assertFalse(ok)
        self.assertIn("REGRESSION", statuses(rows))


class MissingScenario(unittest.TestCase):
    def setUp(self):
        self.reference = run_set()
        self.current = [r for r in run_set() if r["scenario"] != "dashboard"]

    def test_strict_fails_on_missing_scenario(self):
        rows, ok = gate(self.current, self.reference)
        self.assertFalse(ok)
        missing = [row for row in rows if row[-1] == "MISSING case" and "dashboard" in row[1]]
        self.assertTrue(missing, rows)

    def test_non_strict_reports_but_does_not_fail(self):
        rows, ok = gate(self.current, self.reference, strict=False)
        self.assertTrue(ok, rows)
        self.assertIn("not measured", statuses(rows))
        self.assertNotIn("MISSING case", statuses(rows))


class MissingBackend(unittest.TestCase):
    def test_strict_fails_when_a_backend_is_absent(self):
        current = run_set(backends=("gpui-pre",))
        rows, ok = gate(current, run_set())
        self.assertFalse(ok)
        self.assertTrue(any(row[-1] == "MISSING case" and "gpui-fast" in row[1] for row in rows))

    def test_strict_fails_without_idle_measurement(self):
        current = [r for r in run_set() if r["scenario"] != "idle"]
        rows, ok = gate(current, run_set())
        self.assertFalse(ok)
        self.assertTrue(any(row[0] == "idle cpu" and row[-1] == "MISSING case" for row in rows))

    def test_strict_fails_without_release_measurement(self):
        current = [r for r in run_set() if r["scenario"] != "glass-churn"]
        rows, ok = gate(current, run_set())
        self.assertFalse(ok)
        self.assertTrue(any(row[0] == "release" and row[-1] == "MISSING case" for row in rows))

    def test_release_not_required_for_gpui_pre_only_reference(self):
        # gpui-pre has nothing to release: a reference without a gpui-fast
        # churn run does not demand one.
        reference = run_set(backends=("gpui-pre",))
        rows, ok = gate(run_set(backends=("gpui-pre",)), reference)
        self.assertTrue(ok, rows)
        self.assertFalse(any(row[0] == "release" for row in rows))


class MissingMetric(unittest.TestCase):
    def test_strict_fails_when_a_metric_is_absent(self):
        current = run_set()
        for r in current:
            if r["scenario"] == "scroll" and r["stack"] == "prism":
                del r["process"]["cpu_ms_per_frame"]
        rows, ok = gate(current, run_set())
        self.assertFalse(ok)
        self.assertTrue(any(row[0] == "overhead CPU ms/frame" and row[-1] == "MISSING data"
                            for row in rows))

    def test_strict_fails_when_release_flag_is_missing(self):
        current = run_set()
        for r in current:
            if "release" in r:
                del r["release"]["observed"]
        rows, ok = gate(current, run_set())
        self.assertFalse(ok)
        self.assertIn("MISSING data", statuses(rows))

    def test_strict_fails_when_reference_lacks_a_metric(self):
        reference = run_set()
        for r in reference:
            r["memory"] = {}
        rows, ok = gate(run_set(), reference)
        self.assertFalse(ok)
        self.assertTrue(any(row[0] == "memory" and row[-1] == "MISSING reference" for row in rows))

    def test_too_few_runs_fail(self):
        rows, ok = gate(run_set(runs=1), run_set(), min_runs=3)
        self.assertFalse(ok)
        self.assertIn("MISSING data", statuses(rows))

    def test_missing_kit_stack_fails(self):
        current = [r for r in run_set() if not (r["scenario"] == "scroll" and r["stack"] == "kit")]
        rows, ok = gate(current, run_set(), strict=False)
        self.assertFalse(ok)  # a missing stack is a failure even when not strict
        self.assertIn("MISSING kit stack", statuses(rows))


class NothingEvaluated(unittest.TestCase):
    def test_strict_fails_when_no_check_ran(self):
        current = [rec("unrelated", "gpui-pre", "prism", 0)]
        rows, ok = gate(current, run_set())
        self.assertFalse(ok)


class CommandLine(unittest.TestCase):
    def write(self, tmp, name, recs):
        path = Path(tmp) / name
        path.write_text("\n".join(json.dumps(r) for r in recs))
        return str(path)

    def run_main(self, current, reference, *flags):
        with tempfile.TemporaryDirectory() as tmp:
            args = [self.write(tmp, "cur.jsonl", current),
                    "--reference", self.write(tmp, "ref.jsonl", reference),
                    "--min-runs", "3", *flags]
            out = io.StringIO()
            with redirect_stdout(out):
                code = perf_gate.main(args)
            return code, out.getvalue()

    def test_exit_codes(self):
        partial = [r for r in run_set() if r["scenario"] != "dashboard"]
        code, out = self.run_main(partial, run_set(), "--strict")
        self.assertEqual(code, 1, out)
        self.assertIn("MISSING case", out)
        code, out = self.run_main(partial, run_set())
        self.assertEqual(code, 0, out)
        self.assertIn("not measured", out)
        code, out = self.run_main(run_set(), run_set(), "--strict")
        self.assertEqual(code, 0, out)
        self.assertIn("perf_gate: PASS", out)

    def test_tainted_records_do_not_count_as_coverage(self):
        current = run_set()
        for r in current:
            if r["scenario"] == "dashboard":
                r["tainted"] = True
        code, out = self.run_main(current, run_set(), "--strict")
        self.assertEqual(code, 1, out)

    def test_inputs_are_not_mutated(self):
        reference = run_set()
        snapshot = copy.deepcopy(reference)
        gate(run_set(), reference)
        self.assertEqual(reference, snapshot)


if __name__ == "__main__":
    unittest.main()
