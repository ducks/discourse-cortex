import json
import unittest

from compare_probe import outcome
from generate_probe import generate

from regression import classify, marker, precedent


class Replay(unittest.TestCase):
    def test_requires_status_and_exact_observation(self):
        red = marker + "graph-only"
        green = marker + "search-and-watch"
        self.assertEqual(classify(42, red), "graph-only")
        self.assertEqual(classify(0, green), "search-and-watch")
        for code, log in [(1, red), (0, red), (42, green), (0, ""), (42, "timeout"),
                          (0, green + "\n" + red), (0, green + " extra")]:
            with self.subTest(code=code, log=log), self.assertRaises(RuntimeError):
                classify(code, log)

    def test_requires_the_selected_commit_and_test(self):
        edge = dict(key="commons/spec:004-delivery", implementation="abc",
                    **{"from": "discourse-cortex/spec:016-refresh"})
        test = dict(path="tests/delivery.py", project="commons", commit="abc")
        report = dict(related=[edge], tests=[test])
        self.assertEqual(precedent(report), edge)
        for change in [dict(commit="other"), dict(path="other"), dict(project="other")]:
            with self.assertRaises(RuntimeError):
                precedent(dict(report, tests=[test | change]))
        with self.assertRaises(RuntimeError):
            precedent(dict(report, related=[]))


class GeneratedProbe(unittest.TestCase):
    def setUp(self):
        patch = {"path": "web/src/routes/+page.svelte", "diff": "+++ b/file\n@@ -1 +1 @@\n-old\n+new"}
        self.report = {"prompt": "Data: " + json.dumps({"patches": [patch]})}
        self.plan = {"actions": ["search", "draft", "refresh"],
                     "checks": ["request", "results"], "quote": "+new"}

    def test_accept_exact_plan(self):
        self.assertEqual(generate(self.report, json.dumps(self.plan)), self.plan)

    def test_reject_unsupported_actions_and_unverified_claims(self):
        for change in [dict(actions=["search", "shell"]), dict(actions=["search", "clear"]),
                       dict(actions=["search"] + ["focus"] * 6), dict(checks=["input"]),
                       dict(checks=["results", "request", "unknown"]), dict(quote="+invented"),
                       dict(quote="+++ b/file"), dict(code="untrusted")]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                generate(self.report, json.dumps(self.plan | change))
        with self.assertRaises(ValueError):
            generate(self.report, "null")

    def test_require_consistent_browser_verdicts(self):
        self.assertEqual(outcome(42, "CORTEX_PLAN graph-only"), "graph-only")
        self.assertEqual(outcome(0, "CORTEX_PLAN passed"), "passed")
        for code, output in [(1, "timeout"), (0, "CORTEX_PLAN graph-only"),
                             (42, "CORTEX_PLAN passed"), (0, "CORTEX_PLAN passed\nCORTEX_PLAN passed")]:
            with self.assertRaises(RuntimeError):
                outcome(code, output)


if __name__ == "__main__":
    unittest.main()
