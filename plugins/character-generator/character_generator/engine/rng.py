"""Seeded random number generation isolated from global random state.

Reproducibility contract (specification §5.4): the same seed, schema, rule set,
data/provider versions, settings and operation sequence produce the same
generated values. All random draws iterate over deterministic orderings (sorted
or insertion-ordered sequences) — never over unordered sets.
"""

from __future__ import annotations

import random
from typing import Any, Sequence


class SeededRNG:
    """A locally controlled, seeded PRNG.

    Uses :class:`random.Random` (Mersenne Twister) with a fixed seed. It never
    touches the module-level ``random`` state, so the rest of the process (or a
    host application) is unaffected.
    """

    def __init__(self, seed: int | None = None) -> None:
        if seed is None:
            seed = random.SystemRandom().randrange(0, 2**32)
        self.seed: int = seed
        self._rng = random.Random(seed)

    # -- primitive draws ----------------------------------------------------

    def randint(self, a: int, b: int) -> int:
        return self._rng.randint(a, b)

    def uniform(self, a: float, b: float) -> float:
        return self._rng.uniform(a, b)

    def choice(self, seq: Sequence[Any]) -> Any:
        return self._rng.choice(list(seq))

    def sample(self, population: Sequence[Any], k: int) -> list[Any]:
        return self._rng.sample(list(population), k)

    def gauss(self, mu: float, sigma: float) -> float:
        return self._rng.gauss(mu, sigma)

    def random(self) -> float:
        return self._rng.random()

    # -- weighted / probability-mode selection ------------------------------

    def weighted_choice(
        self, items: Sequence[tuple[Any, float]], mode: str = "balanced"
    ) -> Any:
        """Select one item by weight, transformed by the probability mode.

        Probability transformations (specification §5.2), documented and tested:

        - ``realistic``: weight unchanged (source frequencies retained)
        - ``balanced``:  weight**0.5 (compresses dominance, increases variety)
        - ``uniform``:   every weight set to 1 (equal eligibility)
        - ``unusual``:   1/(weight + epsilon) (favours rare records)

        Returns the selected value. Raises ValueError if no items are provided.
        """
        if not items:
            raise ValueError("weighted_choice requires at least one item")
        values = [v for v, _ in items]
        weights = [self._transform_weight(float(w), mode) for _, w in items]
        total = sum(weights)
        if total <= 0:
            raise ValueError("total weight must be positive")
        # Use population/weights form of random.choices for reproducibility.
        return self._rng.choices(values, weights=weights, k=1)[0]

    @staticmethod
    def _transform_weight(weight: float, mode: str) -> float:
        if weight < 0:
            raise ValueError("weights must be non-negative")
        if mode == "realistic":
            return weight
        if mode == "balanced":
            return weight ** 0.5
        if mode == "uniform":
            return 1.0 if weight > 0 else 0.0
        if mode == "unusual":
            epsilon = 1e-6
            if weight <= 0:
                return 0.0
            return 1.0 / (weight + epsilon)
        raise ValueError(f"unknown probability mode {mode!r}")
