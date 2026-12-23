"""Metric canonical units and display conversion (specification §4.4).

Canonical stored values are always metric. Conversions are *presentation
concerns only*: each render recomputes the display string from the canonical
value, so repeated metric/imperial toggles cannot accumulate rounding error.

Supported quantities and display units:

- height: cm  -> cm | ft_in
- weight: kg  -> kg | lb | st_lb
- distance: km -> km | mi
- small: mm -> mm | in
- temperature: °C -> °C | °F
- area: m² -> m² | ft²
- volume: litres -> litres | gal
- speed: km/h -> km/h | mph
- age: years -> years (no alternative)
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

from .errors import ValidationError

# quantity -> canonical unit
CANONICAL_UNITS = {
    "height": "cm",
    "weight": "kg",
    "distance": "km",
    "small": "mm",
    "temperature": "c",
    "area": "m2",
    "volume": "l",
    "speed": "kmh",
    "age": "years",
}

# display unit id -> (quantity, symbol, conversion factor to canonical, offset)
# to_canonical = value * factor + offset
DISPLAY_UNITS: dict[str, tuple[str, str, float, float]] = {
    "cm": ("height", "cm", 1.0, 0.0),
    "ft_in": ("height", "ft/in", 0.3937007874, 0.0),  # 1 cm = 0.3937 in
    "kg": ("weight", "kg", 1.0, 0.0),
    "lb": ("weight", "lb", 2.2046226218, 0.0),
    "st_lb": ("weight", "st/lb", 0.1574730444, 0.0),
    "km": ("distance", "km", 1.0, 0.0),
    "mi": ("distance", "mi", 0.6213711922, 0.0),
    "mm": ("small", "mm", 1.0, 0.0),
    "in": ("small", "in", 0.03937007874, 0.0),
    "c": ("temperature", "°C", 1.0, 0.0),
    "f": ("temperature", "°F", 1.8, 32.0),
    "m2": ("area", "m²", 1.0, 0.0),
    "ft2": ("area", "ft²", 10.763910417, 0.0),
    "l": ("volume", "L", 1.0, 0.0),
    "gal": ("volume", "gal", 0.2641720524, 0.0),
    "kmh": ("speed", "km/h", 1.0, 0.0),
    "mph": ("speed", "mph", 0.6213711922, 0.0),
    "years": ("age", "years", 1.0, 0.0),
}


@dataclass(frozen=True)
class Measurement:
    """A canonical metric measurement with a declared quantity."""

    quantity: str
    value: float
    precision: int = 1

    def __post_init__(self) -> None:
        if self.quantity not in CANONICAL_UNITS:
            raise ValidationError(f"unknown measurement quantity {self.quantity!r}")

    def to_display(self, unit: str) -> str:
        """Render the canonical value in the requested display unit."""
        if unit not in DISPLAY_UNITS:
            raise ValidationError(f"unknown display unit {unit!r}")
        quantity, symbol, factor, offset = DISPLAY_UNITS[unit]
        if quantity != self.quantity:
            raise ValidationError(
                f"display unit {unit!r} is for {quantity!r}, not {self.quantity!r}")
        converted = self.value * factor + offset
        if unit in ("ft_in",):
            return format_ft_in(converted)
        if unit in ("st_lb",):
            return format_st_lb(converted)
        rounded = round(converted, self.precision)
        return f"{rounded:g} {symbol}"


def format_ft_in(total_inches: float) -> str:
    """Format inches as feet and inches, e.g. 70.5 -> 5ft 10.5in."""
    feet = int(total_inches // 12)
    inches = total_inches - feet * 12
    return f"{feet}ft {inches:g}in"


def format_st_lb(total_stone: float) -> str:
    """Format stone as st/lb, e.g. 11.4 -> 11st 5.6lb."""
    stone = int(total_stone)
    pounds = (total_stone - stone) * 14
    return f"{stone}st {pounds:g}lb"


def convert_to_display(
    quantity: str, canonical_value: float, unit: str, precision: int = 1
) -> str:
    """Convenience: build a Measurement and render it (never mutates storage)."""
    return Measurement(quantity, canonical_value, precision).to_display(unit)


def display_value(value: Any, unit: str, precision: int | None = None) -> str:
    """Render a canonical value with an optional display unit.

    For simple quantities this is just the value plus the unit symbol. For
    measurements with alternate display units, converts without mutating the
    stored value.
    """
    if unit is None:
        return str(value)
    # Find the quantity for this unit.
    if unit not in DISPLAY_UNITS:
        return f"{value} {unit}"
    quantity, symbol, factor, offset = DISPLAY_UNITS[unit]
    prec = precision if precision is not None else 1
    if factor == 1.0 and offset == 0.0:
        rounded = round(float(value), prec)
        return f"{rounded:g} {symbol}"
    converted = float(value) * factor + offset
    rounded = round(converted, prec)
    return f"{rounded:g} {symbol}"


def format_measurement(value: Any, unit: str | None, precision: int | None = None) -> str:
    """Render a canonical value for display/export (no storage mutation)."""
    if unit is None:
        return str(value)
    return display_value(value, unit, precision)
