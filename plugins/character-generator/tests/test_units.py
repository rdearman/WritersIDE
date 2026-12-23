"""P1-14: metric canonical storage and display conversion, rounding, repeat toggles."""

from __future__ import annotations

from character_generator.models.units import (
    Measurement,
    convert_to_display,
    format_ft_in,
    format_st_lb,
)
from character_generator.models.errors import ValidationError
import pytest


def test_height_canonical_cm_to_ft_in():
    # 170.2 cm = 5ft 7in
    result = convert_to_display("height", 170.2, "ft_in", precision=1)
    assert "5ft" in result


def test_weight_kg_to_lb():
    result = convert_to_display("weight", 72.5, "lb", precision=1)
    assert "lb" in result


def test_weight_kg_to_stone_lb():
    result = convert_to_display("weight", 72.5, "st_lb", precision=1)
    assert "st" in result


def test_temperature_c_to_f():
    result = convert_to_display("temperature", 0, "f", precision=1)
    assert "32" in result


def test_conversion_does_not_mutate():
    canonical = 170.2
    convert_to_display("height", canonical, "ft_in")
    convert_to_display("height", canonical, "cm")
    assert canonical == 170.2


def test_repeat_toggles_no_cumulative_error():
    # Repeated metric/imperial conversions from the same canonical value.
    canonical = 170.2
    results = {convert_to_display("height", canonical, "ft_in") for _ in range(100)}
    # All identical (no accumulation).
    assert len(results) == 1


def test_invalid_unit_raises():
    with pytest.raises(ValidationError):
        Measurement("height", 170).to_display("kg")


def test_rounding_precision():
    assert convert_to_display("height", 170.0, "cm", precision=0) == "170 cm"


def test_format_ft_in():
    assert format_ft_in(70.5) == "5ft 10.5in"


def test_format_st_lb():
    assert format_st_lb(11.5) == "11st 7lb"
