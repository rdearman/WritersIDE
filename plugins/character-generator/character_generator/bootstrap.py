"""Bootstrap: assemble a Session from bundled schema/rules/profiles/datasets.

The default base directory is the plugin root (the directory containing
``schemas/``, ``rules/``, ``profiles/`` and ``data/``), resolved relative to
this file. Authors may pass an explicit ``base_dir`` or set the
``CHARACTER_GENERATOR_HOME`` environment variable to load custom configuration.
"""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any

import yaml

from .engine.generator import load_rules
from .models.schema import Schema
from .models.errors import ValidationError
from .providers.loaders import load_csv_dataset, load_json_dataset
from .providers.registry import DatasetRegistry
from .service.session import Session


def default_base_dir() -> Path:
    """Return the default configuration base directory."""
    env = os.environ.get("CHARACTER_GENERATOR_HOME")
    if env:
        return Path(env).resolve()
    # Plugin root = directory containing schemas/ data/ rules/ profiles/.
    here = Path(__file__).resolve().parent  # character_generator/
    for candidate in (here.parent, here.parent.parent, here):
        if (candidate / "schemas").is_dir() and (candidate / "data").is_dir():
            return candidate
    return here.parent


def _read_yaml(path: Path) -> Any:
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        raise ValidationError(f"could not read {str(path)!r}: {exc}") from exc
    try:
        return yaml.safe_load(text)
    except yaml.YAMLError as exc:
        raise ValidationError(f"malformed YAML in {str(path)!r}: {exc}") from exc


def load_schema(base_dir: str | Path, schema_id: str = "basic") -> Schema:
    base_dir = Path(base_dir)
    schema_path = base_dir / "schemas" / f"{schema_id}.yaml"
    if not schema_path.is_file():
        raise ValidationError(
            f"schema file {str(schema_path)!r} not found; available: "
            f"{[p.stem for p in (base_dir / 'schemas').glob('*.yaml')]}")
    data = _read_yaml(schema_path)
    return Schema.from_dict(data)


def load_rule_sets(base_dir: str | Path, schema: Schema) -> dict[str, Any]:
    base_dir = Path(base_dir)
    rules: dict[str, Any] = {}
    rules_dir = base_dir / "rules"
    if not rules_dir.is_dir():
        return rules
    for path in sorted(rules_dir.glob("*.yaml")):
        if path.name == "narrative_context.yaml":
            # Context rules target a pseudo-field ("personal_problems_context")
            # that is not a schema attribute; load them separately.
            continue
        data = _read_yaml(path)
        parsed = load_rules(data, schema)
        rules.update(parsed)
    # Load context rules without schema field-name validation.
    ctx_path = rules_dir / "narrative_context.yaml"
    if ctx_path.is_file():
        rules.update(load_context_rules(_read_yaml(ctx_path)))
    return rules


def load_context_rules(data: dict[str, Any]) -> dict[str, Any]:
    """Load context-sensitivity rules (Phase 3A). These use pseudo-fields and
    are not subject to schema attribute-name validation.

    Multiple entries may share the same pseudo-field (e.g.
    ``personal_problems_context``); their conditions are merged into a single
    rule so all context dimensions are considered.
    """
    from .engine.rules import Rule, parse_rule

    merged: dict[str, Rule] = {}
    entries = data.get("rules", [])
    if not isinstance(entries, list):
        raise ValidationError("narrative_context.yaml must contain a 'rules' list")
    for i, item in enumerate(entries):
        rule = parse_rule(item, f"narrative_context[{i}]", known_fields=None)
        if rule.field in merged:
            merged[rule.field].conditions.extend(rule.conditions)
            merged[rule.field].depends_on.extend(
                d for d in rule.depends_on if d not in merged[rule.field].depends_on)
        else:
            merged[rule.field] = rule
    return {field: rule for field, rule in merged.items()}


def load_profiles(base_dir: str | Path) -> dict[str, Any]:
    base_dir = Path(base_dir)
    profiles: dict[str, Any] = {}
    profiles_dir = base_dir / "profiles"
    if not profiles_dir.is_dir():
        return profiles
    for path in sorted(profiles_dir.glob("*.yaml")):
        data = _read_yaml(path)
        if not isinstance(data, dict):
            continue
        # Flatten a top-level "profiles" key and merge "depth_profiles" too.
        nested = data.get("profiles")
        if isinstance(nested, dict):
            profiles.update(nested)
        depth = data.get("depth_profiles")
        if isinstance(depth, dict):
            profiles.update(depth)
        # Also accept a bare mapping of profile name -> settings.
        for key, value in data.items():
            if key in ("profiles", "depth_profiles"):
                continue
            profiles[key] = value
    return profiles


def load_registry(base_dir: str | Path) -> DatasetRegistry:
    base_dir = Path(base_dir)
    registry = DatasetRegistry()
    data_dir = base_dir / "data"
    if not data_dir.is_dir():
        raise ValidationError(f"data directory {str(data_dir)!r} not found")

    for path in sorted(data_dir.rglob("*")):
        if not path.is_file():
            continue
        suffix = path.suffix.lower()
        if suffix == ".csv":
            records = load_csv_dataset(path.read_text(encoding="utf-8-sig"), str(path))
        elif suffix == ".json":
            records = load_json_dataset(json.loads(path.read_text(encoding="utf-8")), str(path))
        elif suffix in (".yaml", ".yml"):
            records = load_json_dataset(_read_yaml(path), str(path))
        else:
            continue
        name = path.stem
        # Use relative path (without data/) as dataset name to allow namespaces.
        rel = path.relative_to(data_dir)
        if rel.parent.name:
            name = str(rel.with_suffix("")).replace(os.sep, "/")
        registry.add(name, records)

    # Load manifests if present.
    for path in sorted(data_dir.rglob("manifest*.yaml")):
        data = _read_yaml(path)
        if isinstance(data, dict):
            registry.manifests.update(data)
    return registry


def create_session(
    base_dir: str | Path | None = None,
    schema_id: str = "basic",
) -> Session:
    """Create a fully assembled Session from bundled configuration."""
    base_dir = Path(base_dir) if base_dir is not None else default_base_dir()
    schema = load_schema(base_dir, schema_id)
    registry = load_registry(base_dir)
    rules = load_rule_sets(base_dir, schema)
    return Session(schema=schema, registry=registry, rules=rules)
