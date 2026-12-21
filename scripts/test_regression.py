import unittest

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


if __name__ == "__main__":
    unittest.main()
