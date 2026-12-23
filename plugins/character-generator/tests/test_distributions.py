"""P1-05 (probability modes statistical tests)."""

from __future__ import annotations

from character_generator.engine.rng import SeededRNG
from character_generator.providers.record import Record
from character_generator.providers.registry import DatasetRegistry


def test_uniform_mode_equal_selection():
    reg = DatasetRegistry()
    reg.add("d", [Record(value="a", weight=90), Record(value="b", weight=9), Record(value="c", weight=1)])
    rng = SeededRNG(1)
    counts = {"a": 0, "b": 0, "c": 0}
    for _ in range(3000):
        counts[reg.select("d", rng, mode="uniform")] += 1
    # Uniform mode should make all roughly equal.
    assert 850 <= counts["a"] <= 1150
    assert 850 <= counts["b"] <= 1150
    assert 850 <= counts["c"] <= 1150


def test_unusual_mode_favours_rare():
    reg = DatasetRegistry()
    reg.add("d", [Record(value="common", weight=1000), Record(value="rare", weight=1)])
    rng = SeededRNG(2)
    counts = {"common": 0, "rare": 0}
    for _ in range(2000):
        counts[reg.select("d", rng, mode="unusual")] += 1
    # Unusual mode should select 'rare' at least as often as 'common'.
    assert counts["rare"] >= counts["common"]


def test_balanced_mode_compresses():
    # Balanced (sqrt) increases rare selection vs realistic.
    reg = DatasetRegistry()
    reg.add("d", [Record(value="common", weight=10000), Record(value="rare", weight=1)])

    def rare_count(mode, seed):
        rng = SeededRNG(seed)
        n = 0
        for _ in range(3000):
            if reg.select("d", rng, mode=mode) == "rare":
                n += 1
        return n

    assert rare_count("balanced", 5) > rare_count("realistic", 5)


def test_weighted_choice_deterministic():
    rng1 = SeededRNG(123)
    rng2 = SeededRNG(123)
    items = [("x", 1.0), ("y", 2.0), ("z", 3.0)]
    seq1 = [rng1.weighted_choice(items) for _ in range(100)]
    seq2 = [rng2.weighted_choice(items) for _ in range(100)]
    assert seq1 == seq2


def test_seed_isolation():
    # Different seeds produce different sequences (almost surely).
    a = [SeededRNG(1).randint(0, 10**6) for _ in range(50)]
    b = [SeededRNG(2).randint(0, 10**6) for _ in range(50)]
    assert a != b
