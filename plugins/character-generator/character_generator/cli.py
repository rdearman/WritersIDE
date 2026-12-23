"""Command-line interface for the character generator.

Automation-friendly commands (specification §13.6). JSON-mode stdout contains
machine-readable output only; diagnostics go to stderr. Non-zero exit codes on
failure. No TUI is required for any batch operation.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

from . import __version__
from .bootstrap import create_session
from .models.errors import ValidationError
from .models.project import GenerationProfile
from .persistence.export import export_json, export_markdown, export_plain_text
from .persistence.store import ProjectStore
from .service.session import new_seed


def _fail(message: str, code: int = 2) -> None:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(code)


def _emit_json(data: Any) -> None:
    print(json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True))


def cmd_assess(args: argparse.Namespace, session) -> int:
    """Assess coherence across many generated dossiers (CG-003 verification)."""
    from .assessment import assess_batch, assess_locked_preservation, assess_personality

    if args.personality:
        result = assess_personality(session.generator, count=args.count, base_seed=args.base_seed)
        if args.format == "json":
            _emit_json(result)
        else:
            print(f"=== personality assessment (count={result['count']}) ===")
            print(f"  MBTI types reached: {result['mbti_types_reached']}/16")
            print(f"  Enneagram types reached: {result['enneagram_types_reached']}/9")
            print(f"  Temperaments reached: {result['temperaments_reached']}/4")
            for k, rng in result["score_ranges"].items():
                print(f"  {k}: {rng[0]}..{rng[1]}")
        return 0

    if args.narrative:
        from .assessment import assess_narrative
        result = assess_narrative(
            session.generator, session.schema, session.registry,
            count=args.count, mode=args.modes[0] if args.modes else "coherent",
            base_seed=args.base_seed)
        if args.format == "json":
            _emit_json(result)
        else:
            print(f"=== narrative assessment (count={result['count']}, mode={result['mode']}) ===")
            print(f"  structural inconsistencies: {result['structural_inconsistencies']}")
            print(f"  duplicate instances: {result['duplicate_instances']}")
            print(f"  total narrative instances: {result['total_narrative_instances']}")
            print("  coverage / avg / max:")
            for k in result["narrative_coverage"]:
                print(f"    {k}: {result['narrative_coverage'][k]} "
                      f"(avg {result['avg_instances'].get(k, 0):.1f}, "
                      f"max {result['max_instances'].get(k, 0)})")
        return 0

    report: dict[str, Any] = {"modes": {}, "locked_preservation": {}}
    for mode in (args.modes or ["coherent"]):
        result = assess_batch(
            session.generator, session.schema, session.registry,
            count=args.count, mode=mode, depth=args.depth, base_seed=args.base_seed)
        report["modes"][mode] = result.to_dict()

    if args.locks:
        preserved, total = assess_locked_preservation(
            session.generator, session.schema, count=args.lock_count,
            mode=args.modes[0] if args.modes else "coherent", base_seed=args.base_seed)
        report["locked_preservation"] = {"preserved": preserved, "total": total}

    if args.format == "json":
        _emit_json(report)
    else:
        for mode, res in report["modes"].items():
            print(f"=== mode: {mode} (count={res['count']}) ===")
            print(f"  structural inconsistencies: {res['structural_inconsistencies']}")
            print(f"  name locale matches/mismatches: {res['name_locale_matches']}/{res['name_locale_mismatches']}")
            print(f"  geo matches/mismatches: {res['geo_matches']}/{res['geo_mismatches']}")
            print(f"  country matches/mismatches: {res['country_matches']}/{res['country_mismatches']}")
            print(f"  age/occupation violations: {res['age_occupation_violations']}")
            print(f"  education/occupation mismatches: {res['education_occupation_mismatches']}")
            print(f"  unset preferred names: {res['unset_preferred_names']}  unset nicknames: {res['unset_nicknames']}")
        if report["locked_preservation"]:
            lp = report["locked_preservation"]
            print(f"locked preservation: {lp['preserved']}/{lp['total']}")
    return 0


def _build_profile(args: argparse.Namespace) -> GenerationProfile:
    seed = args.seed if args.seed is not None else new_seed()
    return GenerationProfile(
        depth=args.depth,
        genre=args.genre,
        setting_year=args.year,
        locale=args.culture,
        probability_mode=args.mode,
        coherence_mode=getattr(args, "coherence", "coherent"),
        frameworks=getattr(args, "frameworks", None) or [],
        seed=seed,
        age_min=args.age_min,
        age_max=args.age_max,
        gender=args.gender,
    )


def cmd_generate(args: argparse.Namespace, session) -> int:
    store = ProjectStore()
    results = []
    for _ in range(args.count):
        profile = _build_profile(args)
        entity = session.create_character()
        values = session.generate_character(entity.id, profile)
        out: dict[str, Any] = {
            "id": entity.id,
            "seed": profile.seed,
            "fields": {k: v.value for k, v in values.items()},
        }
        if args.format == "json":
            results.append(out)
        elif args.format == "text":
            results.append(_render_text_character(entity, session.schema))
    if args.format == "json":
        if args.count == 1:
            _emit_json(results[0])
        else:
            _emit_json(results)
    else:
        print("\n\n".join(results))
    return 0


def _render_text_character(entity, schema) -> str:
    return export_plain_text(entity, schema)


def cmd_alternatives(args: argparse.Namespace, session) -> int:
    session.create_character()
    profile = _build_profile(args)
    entity = session.characters[0]
    # Populate so dependencies are available.
    session.generate_character(entity.id, profile)
    candidates, exhausted = session.alternatives(
        args.attribute, count=args.count, entity_id=entity.id, mode=args.mode)
    if args.format == "json":
        _emit_json({
            "attribute": args.attribute,
            "count": len(candidates),
            "exhausted": exhausted,
            "alternatives": candidates,
        })
    else:
        for i, candidate in enumerate(candidates, 1):
            print(f"{i}. {candidate}")
    return 0


def cmd_data_import(args: argparse.Namespace, session) -> int:
    from .importers import import_csv_file, import_ssa_file
    from .providers.record import Record

    path = Path(args.file)
    if args.format == "ssa":
        records = import_ssa_file(path, year=args.year)
    else:
        records = import_csv_file(path, locale=args.locale, category=args.category, source=args.source)

    if args.json:
        _emit_json({
            "file": str(path),
            "format": args.format,
            "records": len(records),
            "sample": [r.to_dict() for r in records[:args.preview]],
        })
    else:
        print(f"Imported {len(records)} records from {path}")
        for r in records[:args.preview]:
            print(f"  {r.value} (weight={r.weight})")
    return 0


def cmd_schema_validate(args: argparse.Namespace, session) -> int:
    schema = session.schema
    if args.json:
        _emit_json({
            "schema": schema.id,
            "valid": True,
            "categories": len(schema.categories),
            "attributes": len(schema.attributes),
        })
    else:
        print(f"schema {schema.id!r} valid: {len(schema.categories)} categories, "
              f"{len(schema.attributes)} attributes")
    return 0


def cmd_export(args: argparse.Namespace, session) -> int:
    """Export a saved project file to JSON/Markdown/plain-text."""
    store = ProjectStore()
    project = store.load(args.input)
    entity = project.entities[0] if project.entities else None
    if entity is None:
        _fail("project contains no characters")
    if args.format == "json":
        text = export_json(project)
    elif args.format == "markdown":
        text = export_markdown(entity, session.schema, title=project.name, project=project)
    else:
        text = export_plain_text(entity, session.schema, title=project.name, project=project)
    if args.output:
        Path(args.output).write_text(text, encoding="utf-8")
        print(f"wrote {args.output}", file=sys.stderr)
    else:
        print(text)
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="character-generator",
        description="Standalone, offline random character generator for fiction authors.",
    )
    parser.add_argument("--version", action="version", version=f"%(prog)s {__version__}")
    parser.add_argument(
        "--home", type=str, default=None,
        help="configuration base directory (default: bundled plugin root)")
    parser.add_argument(
        "--schema", type=str, default="basic",
        help="schema id to load (default: basic)")

    sub = parser.add_subparsers(dest="command")

    # generate
    p_gen = sub.add_parser("generate", help="Generate one or more characters")
    p_gen.add_argument("--count", type=int, default=1)
    p_gen.add_argument("--depth", type=str, default="standard")
    p_gen.add_argument("--genre", type=str, default="contemporary")
    p_gen.add_argument("--year", type=int, default=None)
    p_gen.add_argument("--culture", type=str, default=None)
    p_gen.add_argument("--mode", type=str, default="balanced")
    p_gen.add_argument("--coherence", type=str, default="coherent",
                       choices=["coherent", "independent", "contradictory"])
    p_gen.add_argument("--frameworks", nargs="*", default=None,
                       help="personality frameworks to generate (mbti, bigfive, hexaco, enneagram, dark_triad, temperaments)")
    p_gen.add_argument("--seed", type=int, default=None)
    p_gen.add_argument("--age-min", type=int, default=None)
    p_gen.add_argument("--age-max", type=int, default=None)
    p_gen.add_argument("--gender", type=str, default=None)
    p_gen.add_argument("--format", choices=["json", "text"], default="text")
    p_gen.add_argument("--output", type=str, default=None)
    p_gen.set_defaults(func=cmd_generate)

    # alternatives
    p_alt = sub.add_parser("alternatives", help="Generate alternative values for an attribute")
    p_alt.add_argument("--attribute", required=True)
    p_alt.add_argument("--count", type=int, default=10)
    p_alt.add_argument("--mode", type=str, default="balanced")
    p_alt.add_argument("--coherence", type=str, default="coherent",
                       choices=["coherent", "independent", "contradictory"])
    p_alt.add_argument("--format", choices=["json", "text"], default="text")
    p_alt.add_argument("--depth", type=str, default="basic")
    p_alt.add_argument("--genre", type=str, default="contemporary")
    p_alt.add_argument("--year", type=int, default=None)
    p_alt.add_argument("--culture", type=str, default=None)
    p_alt.add_argument("--seed", type=int, default=None)
    p_alt.add_argument("--age-min", type=int, default=None)
    p_alt.add_argument("--age-max", type=int, default=None)
    p_alt.add_argument("--gender", type=str, default=None)
    p_alt.set_defaults(func=cmd_alternatives)

    # data import
    p_data = sub.add_parser("data", help="Import and validate author data")
    p_data.add_argument("action", choices=["import"])
    p_data.add_argument("file")
    p_data.add_argument("--format", choices=["csv", "ssa"], default="csv")
    p_data.add_argument("--locale", default=None)
    p_data.add_argument("--category", default=None)
    p_data.add_argument("--source", default=None)
    p_data.add_argument("--year", type=int, default=None)
    p_data.add_argument("--preview", type=int, default=10)
    p_data.add_argument("--json", action="store_true")
    p_data.set_defaults(func=cmd_data_import)

    # schema validate
    p_schema = sub.add_parser("schema", help="Validate a schema file")
    p_schema.add_argument("action", choices=["validate"])
    p_schema.add_argument("--schema", dest="schema_id", default="basic")
    p_schema.add_argument("--json", action="store_true")
    p_schema.set_defaults(func=cmd_schema_validate)

    # export
    p_export = sub.add_parser("export", help="Export a saved project to JSON/Markdown/plain-text")
    p_export.add_argument("input")
    p_export.add_argument("--format", choices=["json", "markdown", "text"], default="markdown")
    p_export.add_argument("--output", type=str, default=None)
    p_export.set_defaults(func=cmd_export)

    # assess (Phase 1A coherence verification)
    p_assess = sub.add_parser("assess", help="Assess coherence across generated dossiers")
    p_assess.add_argument("--count", type=int, default=10000)
    p_assess.add_argument("--depth", type=str, default="comprehensive")
    p_assess.add_argument("--base-seed", type=int, default=0)
    p_assess.add_argument("--modes", nargs="*", default=["coherent"])
    p_assess.add_argument("--locks", action="store_true")
    p_assess.add_argument("--lock-count", type=int, default=1000)
    p_assess.add_argument("--personality", action="store_true")
    p_assess.add_argument("--narrative", action="store_true")
    p_assess.add_argument("--format", choices=["json", "text"], default="text")
    p_assess.set_defaults(func=cmd_assess)

    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if not getattr(args, "command", None):
        # Default: launch the TUI.
        from .tui.app import run_app
        run_app(home=args.home, schema_id=args.schema)
        return 0

    try:
        session = create_session(base_dir=args.home, schema_id=args.schema)
    except ValidationError as exc:
        _fail(str(exc))
        return 2

    try:
        return args.func(args, session)
    except ValidationError as exc:
        _fail(str(exc))
        return 2
    except KeyboardInterrupt:
        return 130


if __name__ == "__main__":
    raise SystemExit(main())
