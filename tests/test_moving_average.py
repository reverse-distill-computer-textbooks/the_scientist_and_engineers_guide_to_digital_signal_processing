from cmath import exp, pi
from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from moving_average import boxcar_gain, running_mean


class MovingAverageTests(unittest.TestCase):
    def test_compare_all_small_windows(self):
        for n in range(7):
            for x in product((-1, 0, 1), repeat=n):
                for width in range(1, 9):
                    for mode in ("zero", "partial", "valid"):
                        windows = [x[max(0, end-width):end] for end in range(1, n+1)]
                        expected = [
                            (sum(w), len(w) if mode == "partial" else width)
                            for w in windows if mode != "valid" or len(w) == width
                        ]
                        self.assertEqual(list(running_mean(x, width, mode)), expected)
        with self.assertRaises(ValueError):
            list(running_mean([], 0, "valid"))

    def test_gain_matches_direct_complex_sum(self):
        for width in range(1, 17):
            for k in range(-16, 17):
                f = k / 32
                gain = abs(sum(exp(-2j*pi*f*j) for j in range(width)) / width)
                self.assertAlmostEqual(boxcar_gain(width, f), gain, places=12)
        with self.assertRaises(ValueError):
            boxcar_gain(4, float("nan"))
