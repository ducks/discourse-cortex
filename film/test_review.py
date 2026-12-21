"""Offline checks against the local Git pair from make code-demo."""
import json
from pathlib import Path
import runpy
import unittest

review = runpy.run_path(str(Path(__file__).with_name("code-review.py")))


class Review(unittest.TestCase):
    def setUp(self):
        self.capture = json.loads((review["out"] / "code-demo.json").read_text())
        self.files = list(review["pair"](self.capture))
        self.result = dict(shared="sync", difference="restart", proposedTest="replay",
                           evidence=[dict(line=n, quote=f[3][n-1].strip())
                                     for f, n in zip(self.files, (46, 173))])

    def test_lines(self):
        checked = review["check"](self.files, self.result)
        self.assertIn("setOffline", checked["evidence"][0]["quote"])
        self.assertIn("signal=KILL", checked["evidence"][1]["quote"])
        self.assertNotIn("llm-mux", review["prompt"](self.files))

    def test_wrong_line(self):
        self.result["evidence"][1]["line"] += 1
        with self.assertRaises(ValueError):
            review["check"](self.files, self.result)

    def test_missing_quote(self):
        self.result["evidence"].pop()
        with self.assertRaises(ValueError):
            review["check"](self.files, self.result)

    def test_unverified(self):
        for peer in self.capture["result"]["matches"][0]["related"]:
            peer.pop("implementation", None)
        with self.assertRaisesRegex(ValueError, "No implementation"):
            list(review["pair"](self.capture))


if __name__ == "__main__":
    unittest.main()
