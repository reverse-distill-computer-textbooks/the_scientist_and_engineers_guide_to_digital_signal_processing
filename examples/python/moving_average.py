"""Causal running mean, exact sum/divisor outputs, and a boxcar gain oracle."""

from collections import deque
from math import pi, sin


def running_mean(samples, width, policy):
    """Yield exact (sum, divisor) pairs for accepted samples.

    "zero": assume missing prehistory is zero; always divide by width.
    "partial": divide by the available sample count during startup.
    "valid": emit nothing until the buffer is full.
    """
    if width < 1 or policy not in ("zero", "partial", "valid"):
        raise ValueError("expected positive width and a known startup policy")
    history = deque()
    total = 0
    for sample in samples:
        if len(history) == width:
            total -= history.popleft()
        total += sample
        history.append(sample)
        if policy == "valid" and len(history) < width:
            continue
        yield total, len(history) if policy == "partial" else width


def boxcar_gain(width, cycles):
    """Steady-state magnitude at a frequency in cycles/sample (one boxcar)."""
    if width < 1 or not -0.5 <= cycles <= 0.5:
        raise ValueError("expected positive width and cycles/sample in [-0.5, 0.5]")
    if cycles == 0:
        return 1.0
    w = pi * cycles
    return abs(sin(width * w) / (width * sin(w)))


def display():
    for mode in ("zero", "partial", "valid"):
        values = running_mean([6, -3, 0, 9], 3, mode)
        print(f"{mode}: " + ", ".join(f"{a}/{b}" for a, b in values))
    print(f"Width-four boxcar gain at 1/4 cycle/sample: {boxcar_gain(4, .25):.6f}")


if __name__ == "__main__":
    display()
