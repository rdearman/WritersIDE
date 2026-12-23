"""Dataset providers: records, manifests, registry and loading.

A *dataset* is a named collection of :class:`Record` values. The engine selects
from datasets uniformly or by weight; it never contains source-specific logic.
A *manifest* records provenance, licence and coverage for a dataset directory.
"""

from __future__ import annotations

from .record import Record  # noqa: F401
from .manifest import DatasetManifest  # noqa: F401
from .registry import DatasetRegistry  # noqa: F401
from .loaders import (  # noqa: F401
    load_csv_dataset,
    load_json_dataset,
    load_yaml_dataset,
    discover_datasets,
)

__all__ = [
    "Record",
    "DatasetManifest",
    "DatasetRegistry",
    "load_csv_dataset",
    "load_json_dataset",
    "load_yaml_dataset",
    "discover_datasets",
]
