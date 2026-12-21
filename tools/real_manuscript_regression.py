#!/usr/bin/env python3
"""Run private, local-only Scrivener import and publication regressions.

The fixture defaults are repository-relative. Reports and generated projects are
private local artifacts and must remain under the ignored regression folders.
"""

from __future__ import annotations

import argparse
import collections
import copy
import datetime as dt
import difflib
import hashlib
import html.parser
import json
import os
import platform
import posixpath
import pathlib
import re
import shutil
import subprocess
import sys
import time
import unicodedata
import zipfile
import xml.etree.ElementTree as ET
from urllib.parse import unquote, urlsplit


BOOKS = {
    "book-01": ("book-01/source/AcceleratedFluency.scriv", "book-01/reference/Accelerated_Fluency.epub", "nonfiction"),
    "book-02": ("book-02/source/ZenGardens.scriv", "book-02/reference/How_To_Create_a_Zen_Garden.epub", "nonfiction"),
    "book-03": ("book-03/source/Les Retraités-Pirates.scriv", "book-03/reference/Les Retraités-Pirates.epub", "fiction"),
}


class TextCollector(html.parser.HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.text: list[str] = []
        self.tags: collections.Counter[str] = collections.Counter()
        self.headings: list[str] = []
        self.links: list[str] = []
        self.images: list[str] = []
        self.ids: set[str] = set()
        self._heading_depth = 0
        self._heading_parts: list[str] = []
        self._suppressed_depth = 0
        self._suppressed = {"head", "script", "style"}

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.tags[tag] += 1
        if tag in self._suppressed:
            self._suppressed_depth += 1
        attrs_map = dict(attrs)
        if attrs_map.get("id"):
            self.ids.add(attrs_map["id"])
        if tag == "a":
            self.links.append(attrs_map.get("href") or "")
        elif tag == "img":
            self.images.append(attrs_map.get("src") or "")
        if re.fullmatch(r"h[1-6]", tag):
            self._heading_depth += 1

    def handle_endtag(self, tag: str) -> None:
        if tag in self._suppressed and self._suppressed_depth:
            self._suppressed_depth -= 1
        if re.fullmatch(r"h[1-6]", tag) and self._heading_depth:
            self.headings.append("".join(self._heading_parts).strip())
            self._heading_parts.clear()
            self._heading_depth -= 1
        if tag in {"p", "div", "li", "br", "tr", "blockquote", "section"}:
            self.text.append("\n")

    def handle_data(self, data: str) -> None:
        if self._suppressed_depth:
            return
        self.text.append(data)
        if self._heading_depth:
            self._heading_parts.append(data)


class RecoveringXhtmlTree(html.parser.HTMLParser):
    """Build a forgiving element tree for malformed historical EPUB XHTML.

    The original bytes are still reported as non-well-formed. This tree is
    only an analysis aid so a broken list or URI does not hide every paragraph
    in an otherwise readable reference chapter.
    """

    _VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"}
    _BLOCK_STARTS = {"address", "article", "blockquote", "div", "dl", "fieldset", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr", "ol", "p", "pre", "section", "table", "ul"}

    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.root: ET.Element | None = None
        self.stack: list[ET.Element] = []

    def _close_through(self, name: str) -> None:
        for index in range(len(self.stack) - 1, -1, -1):
            if self.stack[index].tag.lower() == name:
                del self.stack[index:]
                return

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        name = tag.lower()
        if name == "p" and self.stack and self.stack[-1].tag.lower() == "p":
            self.stack.pop()
        if name == "li":
            self._close_through("li")
        elif name == "tr":
            self._close_through("tr")
        elif name in {"td", "th"}:
            self._close_through("td")
            self._close_through("th")
        elif name in self._BLOCK_STARTS:
            self._close_through("p")
        node = ET.Element(name, {key.lower(): value or "" for key, value in attrs})
        if self.stack:
            self.stack[-1].append(node)
        elif self.root is None:
            self.root = node
        else:
            # Preserve multiple top-level fragments under a synthetic root.
            wrapper = ET.Element("recovered-document")
            wrapper.append(self.root)
            wrapper.append(node)
            self.root = wrapper
        if name not in self._VOID:
            self.stack.append(node)

    def handle_startendtag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.handle_starttag(tag, attrs)
        if tag.lower() not in self._VOID:
            self.handle_endtag(tag)

    def handle_endtag(self, tag: str) -> None:
        self._close_through(tag.lower())

    def handle_data(self, data: str) -> None:
        if not self.stack:
            return
        current = self.stack[-1]
        if len(current):
            current[-1].tail = (current[-1].tail or "") + data
        else:
            current.text = (current.text or "") + data


def epub_semantic_css_rules(css_sources: list[tuple[str, str]]) -> list[dict]:
    """Extract simple class rules that directly carry semantic formatting.

    This is deliberately not a CSS cascade engine. Structural and font rules
    remain in the CSS diff; these simple selectors let semantic formatting
    compare correctly when an EPUB encodes emphasis in a class rather than an
    XHTML ``b``/``i`` element.
    """
    rules = []
    rule_pattern = re.compile(r"([^{}]+)\{([^{}]*)\}", re.DOTALL)
    selector_pattern = re.compile(r"(?:(?P<tag>[A-Za-z][\w-]*))?(?P<classes>(?:\.[\w-]+)+)\Z")
    for css_path, stylesheet in css_sources:
        stylesheet = re.sub(r"/\*.*?\*/", "", stylesheet, flags=re.DOTALL)
        for selectors, declarations in rule_pattern.findall(stylesheet):
            properties = {
                key.strip().lower(): value.strip().lower()
                for declaration in declarations.split(";")
                if ":" in declaration
                for key, value in [declaration.split(":", 1)]
            }
            if not properties:
                continue
            for selector in selectors.split(","):
                selector = selector.strip()
                match = selector_pattern.fullmatch(selector)
                if not match:
                    continue
                rules.append({
                    "source": css_path,
                    "selector": selector,
                    "tag": (match.group("tag") or "").lower(),
                    "classes": set(re.findall(r"\.([\w-]+)", match.group("classes"))),
                    "properties": properties,
                })
    return rules


def epub_document_details(
    source: str,
    document_path: str,
    semantic_css_rules: list[dict] | None = None,
) -> dict:
    """Extract source-located semantic blocks from one EPUB XHTML document."""
    parse_error = None
    recovered = False
    try:
        root = ET.fromstring(source)
    except ET.ParseError as error:
        parse_error = str(error)
        builder = RecoveringXhtmlTree()
        try:
            builder.feed(source)
            builder.close()
            root = builder.root
        except Exception as recovery_error:
            return {
                "path": document_path,
                "parse_error": parse_error,
                "recovery_error": str(recovery_error),
                "blocks": [],
                "paragraphs": [],
                "preformatted": [],
                "headings": [],
                "visible_markdown_artifacts": [],
                "tables": [],
                "images": [],
                "links": [],
                "formatting": [],
                "unicode_counts": {},
            }
        if root is None:
            return {"path": document_path, "parse_error": parse_error, "blocks": [], "paragraphs": [], "preformatted": [], "headings": [], "visible_markdown_artifacts": [], "tables": [], "images": [], "links": [], "formatting": [], "unicode_counts": {}}
        recovered = True

    def tag_name(node: ET.Element) -> str:
        return node.tag.rsplit("}", 1)[-1].lower()

    def text_of(node: ET.Element) -> str:
        return "".join(node.itertext())

    def walk(node: ET.Element, path: str, parent: str = "") -> list[dict]:
        name = tag_name(node)
        blocks: list[dict] = []
        attrs = {key.rsplit("}", 1)[-1].lower(): value for key, value in node.attrib.items()}
        if name in {"p", "h1", "h2", "h3", "h4", "h5", "h6", "li", "pre", "blockquote", "figcaption"}:
            text = unicodedata.normalize("NFC", text_of(node))
            if text.strip() or name in {"pre", "figcaption"}:
                blocks.append({
                    "kind": "heading" if name.startswith("h") else name,
                    "level": int(name[1]) if name.startswith("h") and len(name) == 2 else None,
                    "path": path,
                    "parent": parent,
                    "text": text,
                    "attributes": attrs,
                })
        for child_index, child in enumerate(list(node), 1):
            child_name = tag_name(child)
            blocks.extend(walk(child, f"{path}/{child_name}[{child_index}]", name))
        return blocks

    blocks = walk(root, "/")
    tables = []
    images = []
    links = []
    formatting = []
    parents = {
        id(child): parent
        for parent in root.iter()
        for child in list(parent)
    }

    def element_path(node: ET.Element) -> str:
        parts = []
        while True:
            name = tag_name(node)
            parent = parents.get(id(node))
            if parent is None:
                parts.append(name)
                break
            same_tag_siblings = [child for child in list(parent) if tag_name(child) == name]
            position = same_tag_siblings.index(node) + 1
            parts.append(f"{name}[{position}]")
            node = parent
        return "/" + "/".join(reversed(parts))

    def containing_text_block(node: ET.Element) -> tuple[str | None, str | None]:
        block_names = {"p", "h1", "h2", "h3", "h4", "h5", "h6", "li", "blockquote", "figcaption"}
        current = node
        while True:
            name = tag_name(current)
            if name in block_names:
                return (
                    "heading" if name.startswith("h") else name,
                    unicodedata.normalize("NFC", text_of(current)),
                )
            parent = parents.get(id(current))
            if parent is None:
                return None, None
            current = parent

    for index, node in enumerate(root.iter(), 1):
        name = tag_name(node)
        attrs = {key.rsplit("}", 1)[-1].lower(): value for key, value in node.attrib.items()}
        classes = set(attrs.get("class", "").split())
        style_properties = {}
        matched_css = []
        for rule in semantic_css_rules or []:
            if rule["classes"].issubset(classes) and (not rule["tag"] or rule["tag"] == name):
                style_properties.update(rule["properties"])
                matched_css.append(rule["selector"])
        style_properties.update({
            key.strip().lower(): value.strip().lower()
            for declaration in attrs.get("style", "").split(";")
            if ":" in declaration
            for key, value in [declaration.split(":", 1)]
        })
        semantic_kinds = []
        semantic_kind = {
            "b": "bold", "strong": "bold",
            "i": "italic", "em": "italic",
            "u": "underline", "ins": "underline",
            "s": "strikethrough", "strike": "strikethrough", "del": "strikethrough",
            "sup": "superscript", "sub": "subscript",
        }.get(name)
        if semantic_kind:
            semantic_kinds.append(semantic_kind)
        if style_properties.get("font-weight", "") in {"bold", "bolder", "600", "700", "800", "900"}:
            semantic_kinds.append("bold")
        if style_properties.get("font-style", "") in {"italic", "oblique"}:
            semantic_kinds.append("italic")
        if "underline" in style_properties.get("text-decoration", ""):
            semantic_kinds.append("underline")
        if any(token in style_properties.get("text-decoration", "") for token in ("line-through", "strikethrough")):
            semantic_kinds.append("strikethrough")
        if "small-caps" in style_properties.get("font-variant", ""):
            semantic_kinds.append("small-caps")
        for semantic_kind in dict.fromkeys(semantic_kinds):
            container_kind, container_text = containing_text_block(node)
            formatting.append({
                "kind": semantic_kind,
                "source_element": name,
                "path": element_path(node),
                "text": unicodedata.normalize("NFC", text_of(node)),
                "container_kind": container_kind,
                "container_text": container_text,
                "css_selectors": matched_css,
            })
        if name == "table":
            rows = []
            for row in node.iter():
                if tag_name(row) == "tr":
                    rows.append([
                        {"kind": tag_name(cell), "text": unicodedata.normalize("NFC", text_of(cell)),
                         "rowspan": cell.attrib.get("rowspan"), "colspan": cell.attrib.get("colspan")}
                        for cell in row if tag_name(cell) in {"td", "th"}
                    ])
            tables.append({"index": index, "caption": next((text_of(child) for child in node if tag_name(child) == "caption"), None), "rows": rows})
        elif name == "img":
            images.append({"index": index, "src": attrs.get("src"), "alt": attrs.get("alt"), "title": attrs.get("title"), "parent": tag_name(parents.get(id(node), root))})
        elif name == "a":
            links.append({"index": index, "href": attrs.get("href"), "label": unicodedata.normalize("NFC", text_of(node))})

    all_text = "\n".join(block["text"] for block in blocks)
    return {
        "path": document_path,
        "parse_error": parse_error,
        "recovered_from_malformed_xhtml": recovered,
        "blocks": blocks,
        "paragraphs": [block for block in blocks if block["kind"] == "p"],
        "preformatted": [block for block in blocks if block["kind"] == "pre"],
        "headings": [block for block in blocks if block["kind"] == "heading"],
        "visible_markdown_artifacts": [
            {"path": block["path"], "text": block["text"]}
            for block in blocks
            if re.search(r"(?<!\\)(?:\*\*|\*|__|~~|`{1,3})", block["text"])
        ],
        "tables": tables,
        "images": images,
        "links": links,
        "formatting": formatting,
        "unicode_counts": dict(sorted(collections.Counter(
            f"U+{ord(character):04X} {unicodedata.name(character, 'UNNAMED')}"
            for character in all_text if not character.isalnum() and not character.isspace()
        ).items())),
    }


def detailed_epub_difference(
    reference: dict,
    generated: dict,
    source_fidelity: dict | None = None,
) -> dict:
    """Return content-bearing, source-located comparison evidence for local reports."""
    if source_fidelity is None:
        stage_evidence = {
            "status": "not-available",
            "evidence": "This comparison did not include source-to-persisted body verification.",
            "probable_stages": [
                "historical source revision or conversion",
                "Scrivener compile selection",
                "WIDE Compile IR or renderer",
            ],
            "ruled_out": [],
        }
    else:
        checked = source_fidelity.get("manuscript_bodies_checked", 0)
        raw_exact = source_fidelity.get("exactly_preserved", 0)
        exact = source_fidelity.get("exact_after_import_policy", raw_exact)
        missing = source_fidelity.get("missing_destination_count", 0)
        changed = source_fidelity.get(
            "unexplained_changed_body_count",
            source_fidelity.get("changed_body_count", 0),
        )
        if checked and exact == checked and not missing and not changed:
            stage_evidence = {
                "status": "source-bodies-preserved-after-import-policy-and-reopen",
                "evidence": (
                    f"All {exact} checked manuscript bodies match the extracted Scrivener "
                    f"bodies after save/reopen and configured safe input normalisation "
                    f"({raw_exact} raw-exact; "
                    f"{source_fidelity.get('matched_after_safe_policy_normalisation', 0)} "
                    "matched after policy normalisation); extraction and persistence are "
                    "not indicated by those body checks."
                ),
                "probable_stages": [
                    "Scrivener compile selection and section-layout mapping",
                    "WIDE Compile IR inclusion or structural presentation",
                    "publication renderer",
                    "historical source revision or Calibre conversion",
                ],
                "ruled_out": [
                    "unexplained RTF extraction changes in the checked manuscript bodies",
                    "unexplained canonical manuscript persistence changes",
                ],
            }
        else:
            stage_evidence = {
                "status": "source-body-mismatch",
                "evidence": (
                    f"{exact}/{checked} checked manuscript bodies match after configured "
                    f"policy and reopen ({raw_exact} raw-exact); {missing} destinations "
                    f"are missing and {changed} persisted bodies have unexplained changes."
                ),
                "probable_stages": [
                    "Scrivener extraction or import mapping",
                    "canonical manuscript persistence",
                    "Scrivener compile selection and section-layout mapping",
                    "WIDE Compile IR or renderer",
                    "historical source revision or Calibre conversion",
                ],
                "ruled_out": [],
            }
    left = [
        {"document": document["path"], "paragraph": index,
         "path": block.get("path"), "text": block["text"]}
        for document in reference.get("documents", [])
        for index, block in enumerate(document.get("paragraphs", []), 1)
    ]
    right = [
        {"document": document["path"], "paragraph": index,
         "path": block.get("path"), "text": block["text"]}
        for document in generated.get("documents", [])
        for index, block in enumerate(document.get("paragraphs", []), 1)
    ]
    left_values = [unicodedata.normalize("NFC", item["text"]) for item in left]
    right_values = [unicodedata.normalize("NFC", item["text"]) for item in right]
    matcher = difflib.SequenceMatcher(a=left_values, b=right_values, autojunk=False)
    paragraph_changes = []
    for operation, a0, a1, b0, b1 in matcher.get_opcodes():
        if operation == "equal":
            continue
        expected = left[a0:a1]
        actual = right[b0:b1]
        character_differences = []
        # Pair paragraphs only when the changed region has matching cardinality.
        # Otherwise the outer report still records the full insertion/deletion
        # region without implying a paragraph correspondence that is not known.
        if len(expected) == len(actual):
            for expected_paragraph, actual_paragraph in zip(expected, actual):
                expected_text = unicodedata.normalize("NFC", expected_paragraph["text"])
                actual_text = unicodedata.normalize("NFC", actual_paragraph["text"])
                char_matcher = difflib.SequenceMatcher(
                    a=expected_text, b=actual_text, autojunk=False
                )
                edits = []
                for char_operation, ca0, ca1, cb0, cb1 in char_matcher.get_opcodes():
                    if char_operation == "equal":
                        continue
                    removed = expected_text[ca0:ca1]
                    inserted = actual_text[cb0:cb1]
                    removed_counts = collections.Counter(removed)
                    inserted_counts = collections.Counter(inserted)

                    def describe_chars(counts: collections.Counter[str]) -> list[dict]:
                        return [
                            {
                                "character": character,
                                "codepoint": f"U+{ord(character):04X}",
                                "name": unicodedata.name(character, "UNNAMED"),
                                "count": count,
                            }
                            for character, count in sorted(counts.items())
                        ]

                    edits.append({
                        "operation": char_operation,
                        "reference_range": [ca0, ca1],
                        "generated_range": [cb0, cb1],
                        "reference_text": removed,
                        "generated_text": inserted,
                        "missing_characters": describe_chars(removed_counts),
                        "additional_characters": describe_chars(inserted_counts),
                    })
                character_differences.append({
                    "reference_document": expected_paragraph["document"],
                    "reference_location": expected_paragraph["path"],
                    "generated_document": actual_paragraph["document"],
                    "generated_location": actual_paragraph["path"],
                    "edits": edits,
                })
        paragraph_changes.append({
            "operation": operation,
            "reference": expected,
            "generated": actual,
            "character_differences": character_differences,
            "probable_stage": "; ".join(stage_evidence["probable_stages"]),
            "stage_evidence": stage_evidence,
        })

    left_text = "\n".join(left_values)
    right_text = "\n".join(right_values)
    left_chars = collections.Counter(left_text)
    right_chars = collections.Counter(right_text)
    character_diff = {
        "missing_from_generated": [
            {"character": character, "codepoint": f"U+{ord(character):04X}", "count": count}
            for character, count in sorted((left_chars - right_chars).items())
        ],
        "additional_in_generated": [
            {"character": character, "codepoint": f"U+{ord(character):04X}", "count": count}
            for character, count in sorted((right_chars - left_chars).items())
        ],
    }
    ref_docs = reference.get("documents", [])
    gen_docs = generated.get("documents", [])
    reference_formatting = [
        {"document": document["path"], "spine_index": spine_index, **mark}
        for spine_index, document in enumerate(ref_docs)
        for mark in document.get("formatting", [])
    ]
    generated_formatting = [
        {"document": document["path"], "spine_index": spine_index, **mark}
        for spine_index, document in enumerate(gen_docs)
        for mark in document.get("formatting", [])
    ]

    def formatting_key(mark: dict) -> tuple[int, str, str, str, str]:
        # Equivalent XHTML elements compare by meaning, while paragraph text
        # and spine order keep repeated or moved phrases from masking changes.
        return (
            mark["spine_index"], mark["kind"],
            str(mark.get("container_kind") or ""),
            unicodedata.normalize("NFC", mark.get("container_text") or mark["text"]),
            unicodedata.normalize("NFC", mark["text"]),
        )

    ref_marks = collections.Counter(formatting_key(mark) for mark in reference_formatting)
    gen_marks = collections.Counter(formatting_key(mark) for mark in generated_formatting)

    def formatting_delta(before: collections.Counter, after: collections.Counter, source_marks: list[dict]) -> list[dict]:
        result = []
        for (spine_index, kind, container_kind, container_text, text), count in sorted((before - after).items()):
            locations = [
                {
                    "document": mark["document"], "path": mark["path"],
                    "source_element": mark["source_element"],
                    "spine_index": mark["spine_index"],
                    "container_kind": mark.get("container_kind"),
                    "container_text": mark.get("container_text"),
                }
                for mark in source_marks
                if formatting_key(mark) == (spine_index, kind, container_kind, container_text, text)
            ]
            result.append({
                "kind": kind, "text": text, "count": count, "locations": locations,
                "spine_index": spine_index, "container_kind": container_kind,
                "container_text": container_text,
            })
        return result

    formatting_difference = {
        "reference": reference_formatting,
        "generated": generated_formatting,
        "missing_from_generated": formatting_delta(ref_marks, gen_marks, reference_formatting),
        "additional_in_generated": formatting_delta(gen_marks, ref_marks, generated_formatting),
    }
    reference_css = reference.get("css_summary", {})
    generated_css = generated.get("css_summary", {})
    css_differences = {}
    for key in ("font_families", "font_sizes", "font_weights", "font_styles", "declarations"):
        before = collections.Counter(reference_css.get(key, []))
        after = collections.Counter(generated_css.get(key, []))
        removed = sorted((before - after).elements())
        added = sorted((after - before).elements())
        if removed or added:
            css_differences[key] = {"removed_from_generated": removed, "added_in_generated": added}
    reference_metadata = reference.get("metadata", {})
    generated_metadata = generated.get("metadata", {})
    metadata_differences = {
        key: {"reference": reference_metadata.get(key), "generated": generated_metadata.get(key)}
        for key in sorted(reference_metadata.keys() | generated_metadata.keys())
        if reference_metadata.get(key) != generated_metadata.get(key)
    }
    return {
        "paragraphs": {
            "reference_count": len(left), "generated_count": len(right),
            "changed_regions": paragraph_changes,
        },
        "characters": character_diff,
        "semantic_formatting": formatting_difference,
        "document_details": {
            "reference": [{key: doc.get(key) for key in ("path", "headings", "preformatted", "visible_markdown_artifacts", "tables", "images", "links", "formatting")} for doc in ref_docs],
            "generated": [{key: doc.get(key) for key in ("path", "headings", "preformatted", "visible_markdown_artifacts", "tables", "images", "links", "formatting")} for doc in gen_docs],
        },
        "css": {
            "reference": reference_css,
            "generated": generated_css,
            "differences": css_differences,
        },
        "metadata": {
            "reference": reference_metadata,
            "generated": generated_metadata,
            "differences": metadata_differences,
        },
        "navigation": {"reference": reference.get("navigation_entries", []), "generated": generated.get("navigation_entries", [])},
        "limitations": [
            "Historical EPUBs may reflect an earlier Scrivener revision or Calibre conversion; paragraph differences require source-side evidence before defect classification.",
            "CSS summary records declared rules and font declarations; it is not a full browser cascade or visual layout engine.",
        ],
    }


def run(command: list[str], *, env: dict[str, str], capture: bool = True) -> str:
    result = subprocess.run(command, env=env, text=True, capture_output=capture)
    if result.returncode:
        detail = result.stderr[-4000:] if result.stderr else "(no stderr)"
        raise RuntimeError(f"command failed ({result.returncode}): {command[0]} …\n{detail}")
    return result.stdout if capture else ""


def tree_fingerprint(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    for item in sorted(path.rglob("*")):
        if item.is_symlink():
            raise RuntimeError(f"fixture contains a symlink; refusing to follow it: {item}")
        if item.is_file():
            digest.update(item.relative_to(path).as_posix().encode())
            digest.update(b"\0")
            with item.open("rb") as handle:
                for block in iter(lambda: handle.read(1024 * 1024), b""):
                    digest.update(block)
            digest.update(b"\0")
    return digest.hexdigest()


def make_plan(inventory: dict, book_type: str) -> dict:
    items = inventory["items"]
    by_id = {item["source_document_id"]: item for item in items}
    children: dict[str, list[dict]] = collections.defaultdict(list)
    for item in items:
        parent = item.get("parent_source_id")
        if parent:
            children[parent].append(item)
    decisions: dict[str, dict] = {}

    # Mirror the production import planner's explicit compile-matter mapping.
    # Scrivener can select a document under Project Notes as front/back matter
    # for one format; that document must not be lost as private Research in the
    # regression import. Conflicting assignments remain unresolved.
    matter_roles: dict[str, str] = {}
    for source_format in inventory.get("compile_settings", {}).get("formats", []):
        for enabled_key, source_key, role in (
            ("add_default_front_matter", "default_front_matter_id", "FrontMatter"),
            ("add_default_back_matter", "default_back_matter_id", "BackMatter"),
        ):
            source_id = source_format.get(source_key)
            if source_format.get(enabled_key) is not True or source_id not in by_id:
                continue
            prior = matter_roles.get(source_id)
            matter_roles[source_id] = role if prior in (None, role) else "Unmapped"

    matter_containers: set[str] = set()
    for source_id in matter_roles:
        parent_id = by_id[source_id].get("parent_source_id")
        while parent_id in by_id:
            parent = by_id[parent_id]
            if parent.get("area") == "trash":
                break
            if parent.get("area") == "manuscript" and parent_id not in matter_roles:
                matter_containers.add(parent_id)
            parent_id = parent.get("parent_source_id")

    def descendants_have_nested_structure(item: dict) -> bool:
        descendants = children[item["source_document_id"]]
        return any(
            child.get("type_code", "").lower() in {"folder", "draftfolder"}
            or bool(children[child["source_document_id"]])
            for child in descendants
        )

    for item in items:
        source_id = item["source_document_id"]
        parent_id = item.get("parent_source_id")
        code = (item.get("type_code") or "").lower()
        area = item.get("area", "unknown")
        nested = children[source_id]

        if area == "trash":
            kind = "Skip"
        elif source_id in matter_roles:
            kind = matter_roles[source_id]
        elif source_id in matter_containers:
            kind = "Section"
        elif area in {"research", "unknown"}:
            kind = "Research"
        elif book_type == "nonfiction":
            if code in {"folder", "draftfolder"} or nested:
                kind = "Section"
            elif parent_id is None:
                kind = "Chapter"
            else:
                parent_kind = decisions[parent_id]["destination_kind"]
                kind = "Chapter" if parent_kind == "Section" else "Section"
        elif code in {"draftfolder", "folder"}:
            if parent_id is None or descendants_have_nested_structure(item):
                kind = "Section"
            else:
                parent_kind = decisions.get(parent_id, {}).get("destination_kind")
                kind = "Chapter" if parent_kind == "Section" else "Section"
        elif nested:
            kind = "Section"
        elif parent_id is None:
            kind = "Section"
        else:
            parent_kind = decisions[parent_id]["destination_kind"]
            if parent_kind == "Chapter":
                kind = "Scene"
            else:
                kind = "Chapter"

        decisions[source_id] = {
            "source_document_id": source_id,
            "destination_kind": kind,
            "title_override": None,
            "include_in_import": kind != "Skip",
        }
    del by_id
    return {"decisions": list(decisions.values())}


def epub_semantics(path: pathlib.Path) -> dict:
    with zipfile.ZipFile(path) as archive:
        names = set(archive.namelist())
        container = ET.fromstring(archive.read("META-INF/container.xml"))
        rootfile = next(node for node in container.iter() if node.tag.endswith("rootfile"))
        package_path = rootfile.attrib["full-path"]
        package_dir = pathlib.PurePosixPath(package_path).parent
        package = ET.fromstring(archive.read(package_path))
        ns = {"opf": "http://www.idpf.org/2007/opf", "dc": "http://purl.org/dc/elements/1.1/"}
        manifest = {
            node.attrib["id"]: (package_dir / unquote(node.attrib["href"])).as_posix()
            for node in package.findall("opf:manifest/opf:item", ns)
        }
        spine = [node.attrib["idref"] for node in package.findall("opf:spine/opf:itemref", ns)]
        collectors = []
        documents = []
        css_sources = []
        for node in package.findall("opf:manifest/opf:item", ns):
            if node.attrib.get("media-type") != "text/css":
                continue
            css_path = (package_dir / unquote(node.attrib["href"])).as_posix()
            if css_path in names:
                css_sources.append((css_path, archive.read(css_path).decode("utf-8", errors="replace")))
        semantic_css_rules = epub_semantic_css_rules(css_sources)
        nav_collector = None
        for item_id in spine:
            href = manifest[item_id]
            if href not in names:
                raise RuntimeError(f"EPUB spine points to missing content: {path.name}")
            source = archive.read(href).decode("utf-8", errors="replace")
            collector = TextCollector()
            collector.feed(source)
            collectors.append((href, collector))
            documents.append(epub_document_details(source, href, semantic_css_rules))
        nav_item = next(
            (node for node in package.findall("opf:manifest/opf:item", ns)
             if "nav" in node.attrib.get("properties", "").split()),
            None,
        )
        navigation: list[dict] = []
        spine_target_index = {
            posixpath.normpath(manifest[item_id]): index
            for index, item_id in enumerate(spine)
        }
        if nav_item is not None:
            nav_path = (package_dir / unquote(nav_item.attrib["href"])).as_posix()
            if nav_path in names:
                nav_root = ET.fromstring(archive.read(nav_path))

                def nav_walk(ordered_list: ET.Element, level: int) -> None:
                    for li in ordered_list:
                        if li.tag.rsplit("}", 1)[-1] != "li":
                            continue
                        anchor = next((child for child in li if child.tag.rsplit("}", 1)[-1] == "a"), None)
                        if anchor is not None:
                            label = " ".join("".join(anchor.itertext()).split())
                            target = anchor.attrib.get("href", "").split("#", 1)[0]
                            resolved = posixpath.normpath(
                                posixpath.join(posixpath.dirname(nav_path), unquote(target))
                            )
                            navigation.append({
                                "level": level,
                                "label": label,
                                "spine_target": spine_target_index.get(resolved),
                            })
                        for child in li:
                            if child.tag.rsplit("}", 1)[-1] == "ol":
                                nav_walk(child, level + 1)

                for nav in nav_root.iter():
                    if nav.tag.rsplit("}", 1)[-1] == "nav":
                        nav_type = next((value for key, value in nav.attrib.items() if key.endswith("type")), "")
                        if nav_type == "toc":
                            listing = next((child for child in nav if child.tag.rsplit("}", 1)[-1] == "ol"), None)
                            if listing is not None:
                                nav_walk(listing, 1)
                            break
        else:
            toc_id = next((node.attrib.get("toc") for node in package if node.tag.endswith("spine")), None)
            ncx_item = next((node for node in package.findall("opf:manifest/opf:item", ns)
                             if node.attrib.get("id") == toc_id), None)
            if ncx_item is not None:
                ncx_path = (package_dir / unquote(ncx_item.attrib["href"])).as_posix()
                if ncx_path in names:
                    ncx = ET.fromstring(archive.read(ncx_path))

                    def ncx_walk(container: ET.Element, level: int) -> None:
                        for point in container:
                            if point.tag.rsplit("}", 1)[-1] != "navPoint":
                                continue
                            label_node = next((node for node in point.iter() if node.tag.rsplit("}", 1)[-1] == "text"), None)
                            content = next((node for node in point if node.tag.rsplit("}", 1)[-1] == "content"), None)
                            target = "" if content is None else content.attrib.get("src", "").split("#", 1)[0]
                            resolved = posixpath.normpath(
                                posixpath.join(posixpath.dirname(ncx_path), unquote(target))
                            )
                            navigation.append({
                                "level": level,
                                "label": " ".join("".join(label_node.itertext()).split()) if label_node is not None else "",
                                "spine_target": spine_target_index.get(resolved),
                            })
                            ncx_walk(point, level + 1)

                    nav_map = next((node for node in ncx.iter() if node.tag.rsplit("}", 1)[-1] == "navMap"), None)
                    if nav_map is not None:
                        ncx_walk(nav_map, 1)

        raw_text = "\n".join("".join(collector.text) for _, collector in collectors)
        normal_text = unicodedata.normalize("NFC", raw_text)
        tokens = re.findall(r"\w+|[^\w\s]", normal_text, flags=re.UNICODE)
        metadata = {}
        for child in package:
            if child.tag.endswith("metadata"):
                metadata = {
                    node.tag.rsplit("}", 1)[-1]: (node.text or "").strip()
                    for node in child
                    if node.tag.rsplit("}", 1)[-1] in {
                        "title", "creator", "language", "identifier", "date", "rights", "publisher", "subject", "description", "type", "format", "source", "relation"
                    }
                }
        css_joined = "\n".join(source for _, source in css_sources)
        css_summary = {
            "files": [path for path, _ in css_sources],
            "font_families": sorted(set(re.findall(r"(?i)font-family\s*:\s*([^;}]+)", css_joined))),
            "font_sizes": sorted(set(re.findall(r"(?i)font-size\s*:\s*([^;}]+)", css_joined))),
            "font_weights": sorted(set(re.findall(r"(?i)font-weight\s*:\s*([^;}]+)", css_joined))),
            "font_styles": sorted(set(re.findall(r"(?i)font-style\s*:\s*([^;}]+)", css_joined))),
            "declarations": sorted(set(re.findall(r"([\w-]+\s*:\s*[^;}]+)", css_joined))),
        }
        headings = [heading for _, c in collectors for heading in c.headings if heading]
        counts = collections.Counter()
        for _, collector in collectors:
            counts.update(collector.tags)
        asset_hashes = []
        decoded_asset_hashes = []
        try:
            from PIL import Image
            from io import BytesIO
            image_decoder = Image
        except ImportError:
            image_decoder = None
        missing_image_references = 0
        for href, collector in collectors:
            for image_ref in collector.images:
                image_path = posixpath.normpath(
                    posixpath.join(posixpath.dirname(href), unquote(image_ref.split("#", 1)[0]))
                )
                if image_path in names:
                    image_bytes = archive.read(image_path)
                    asset_hashes.append(hashlib.sha256(image_bytes).hexdigest())
                    if image_decoder is not None:
                        try:
                            with image_decoder.open(BytesIO(image_bytes)) as decoded:
                                rgba = decoded.convert("RGBA")
                                canonical = (
                                    str(rgba.size).encode("ascii") + b"\0" + rgba.tobytes()
                                )
                            decoded_asset_hashes.append(hashlib.sha256(canonical).hexdigest())
                        except Exception:
                            decoded_asset_hashes.append("unreadable")
                else:
                    missing_image_references += 1
        link_hashes = []
        broken_link_references = 0
        internal_link_count = 0
        external_link_count = 0
        unsupported_link_scheme_count = 0
        ids_by_path = {href: collector.ids for href, collector in collectors}
        for source_href, collector in collectors:
            for link in collector.links:
                link_hashes.append(hashlib.sha256(link.encode("utf-8")).hexdigest())
                parsed = urlsplit(link)
                if parsed.scheme:
                    if parsed.scheme.lower() in {"http", "https", "mailto"}:
                        external_link_count += 1
                    else:
                        unsupported_link_scheme_count += 1
                    continue
                internal_link_count += 1
                target_path = source_href
                if parsed.path:
                    target_path = posixpath.normpath(
                        posixpath.join(
                            posixpath.dirname(source_href),
                            unquote(parsed.path.lstrip("/")),
                        )
                    )
                    if target_path not in names:
                        broken_link_references += 1
                        continue
                if parsed.fragment and parsed.fragment not in ids_by_path.get(target_path, set()):
                    broken_link_references += 1
        return {
            "spine_documents": len(spine),
            "text_token_count": len(tokens),
            "text_sha256": hashlib.sha256(normal_text.encode()).hexdigest(),
            "headings": headings,
            "documents": documents,
            "css_summary": css_summary,
            "paragraph_count": counts["p"],
            "list_items": counts["li"],
            "table_rows": counts["tr"],
            "table_cells": counts["td"] + counts["th"],
            "preformatted_blocks": counts["pre"],
            "code_elements": counts["code"],
            "bold_elements": counts["b"] + counts["strong"],
            "italic_elements": counts["i"] + counts["em"],
            "images": sum(len(c.images) for _, c in collectors),
            "image_asset_sha256": sorted(asset_hashes),
            "decoded_image_sha256": sorted(decoded_asset_hashes),
            "missing_image_references": missing_image_references,
            "links": sum(len(c.links) for _, c in collectors),
            "internal_links": internal_link_count,
            "external_links": external_link_count,
            "unsupported_link_schemes": unsupported_link_scheme_count,
            "broken_link_references": broken_link_references,
            "link_target_sha256": sorted(link_hashes),
            "notes": sum(1 for href, c in collectors if "footnote" in href.lower() or "endnote" in href.lower())
            + counts["aside"],
            "navigation_text_sha256": hashlib.sha256(
                json.dumps(navigation, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
            ).hexdigest() if navigation else None,
            "navigation_links": len(navigation),
            "navigation_entries": navigation,
            "metadata": metadata,
            "tokens_private": tokens,
        }


def project_text_counts(project: pathlib.Path) -> dict:
    import sqlite3

    db = sqlite3.connect(project / "story.db")
    try:
        tables = {row[0] for row in db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
        units = []
        for table in ("scene_content", "content_unit"):
            if table not in tables:
                continue
            path_column = "relative_path"
            id_column = "scene_id" if table == "scene_content" else "id"
            for entity_id, relative_path in db.execute(f"SELECT {id_column}, {path_column} FROM {table}"):
                text_path = project / relative_path
                content = text_path.read_text(encoding="utf-8") if text_path.exists() else ""
                units.append((table, entity_id, content))
        return {
            "text_units": len(units),
            "word_count": sum(len(re.findall(r"\w+", text, flags=re.UNICODE)) for _, _, text in units),
            "content_sha256": hashlib.sha256("\0".join(text for _, _, text in units).encode()).hexdigest(),
        }
    finally:
        db.close()


def canonical_markdown_diagnostics(project: pathlib.Path) -> dict:
    """Summarise likely source-vs-renderer causes without copying prose to logs."""
    import sqlite3

    db = sqlite3.connect(project / "story.db")
    result = {"documents": 0, "explicit_code_fences": 0, "indented_lines": 0,
              "tab_indented_lines": 0, "markdown_emphasis_delimiters": 0,
              "unresolved_image_placeholders": 0, "unresolved_variables": 0,
              "rtf_escape_residue": 0}
    try:
        tables = {row[0] for row in db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
        for table in ("scene_content", "content_unit"):
            if table not in tables:
                continue
            id_column = "scene_id" if table == "scene_content" else "id"
            rows = db.execute(f"SELECT {id_column}, relative_path FROM {table}").fetchall()
            for entity_id, relative_path in rows:
                path = project / relative_path
                text = path.read_text(encoding="utf-8") if path.is_file() else ""
                result["documents"] += 1
                result["explicit_code_fences"] += len(re.findall(r"(?m)^\s*(```|~~~)", text)) // 2
                result["indented_lines"] += len(re.findall(r"(?m)^(?: {4,}|\t+)[^\n]+", text))
                result["tab_indented_lines"] += len(re.findall(r"(?m)^\t+[^\n]+", text))
                result["markdown_emphasis_delimiters"] += len(re.findall(r"(?<!\\)(?:\*\*|__|~~)", text))
                result["unresolved_image_placeholders"] += len(re.findall(r"(?i)SPECIAL_IMAGE|(?:IMAGE|FIGURE)_PLACEHOLDER", text))
                result["unresolved_variables"] += len(re.findall(r"<\$[^>]+>", text))
                result["rtf_escape_residue"] += len(re.findall(r"(?i)(?:\\'[0-9a-f]{2}|\\u-?\d+\??)", text))
        return result
    finally:
        db.close()


def verify_imported_source_content(project: pathlib.Path) -> dict:
    """Compare extracted Scrivener bodies with their persisted destinations.

    Only counts and hashes are returned, so report summaries never need to
    contain manuscript text.
    """
    import sqlite3

    db = sqlite3.connect(project / "story.db")
    db.row_factory = sqlite3.Row
    checked = 0
    matched = 0
    policy_matched = 0
    unexplained_changed = 0
    policy_normalised_codepoints: collections.Counter[str] = collections.Counter()
    missing: list[str] = []
    changed: list[str] = []
    excluded_trash = 0
    research_checked = 0
    research_matched = 0
    manuscript_bodies = 0
    body_items = 0
    try:
        sources = db.execute(
            """SELECT id, source_document_id, raw_fields, mapping_decision
               FROM import_source_item ORDER BY source_document_id"""
        ).fetchall()
        for source in sources:
            raw = json.loads(source["raw_fields"] or "{}")
            binder = raw.get("binder_item", {})
            original = binder.get("content_markdown")
            if original is None:
                continue
            body_items += 1
            area = binder.get("area", "unknown")
            if area == "trash":
                excluded_trash += 1
                continue
            destinations = db.execute(
                """SELECT destination_type, destination_id
                   FROM entity_provenance WHERE source_item_id = ?""",
                (source["id"],),
            ).fetchall()
            source_hash = hashlib.sha256(original.encode("utf-8")).hexdigest()
            destination_types = {destination["destination_type"] for destination in destinations}
            manuscript_destination_types = {"content_unit", "scene"}
            # Scrivener's `area` is not a semantic destination. In particular,
            # selected front/back matter can arrive with area `unknown` but be
            # persisted as a content unit. Some imported manuscript documents
            # also have a reading-index record, so a manuscript destination
            # takes precedence over the secondary reading index.
            if not destination_types & manuscript_destination_types and (
                "reading" in destination_types or area == "research"
            ):
                research_checked += 1
                exact_research = False
                for destination in destinations:
                    if destination["destination_type"] != "reading":
                        continue
                    row = db.execute(
                        "SELECT extracted_text FROM reading_document WHERE id = ?",
                        (destination["destination_id"],),
                    ).fetchone()
                    if row and hashlib.sha256((row["extracted_text"] or "").encode("utf-8")).hexdigest() == source_hash:
                        exact_research = True
                        break
                if exact_research:
                    research_matched += 1
                else:
                    missing.append(source["source_document_id"])
                continue
            if not destinations:
                if area == "research":
                    research_checked += 1
                missing.append(source["source_document_id"])
                continue
            checked += 1
            manuscript_bodies += 1
            found = False
            exact = False
            for destination in destinations:
                if destination["destination_type"] == "content_unit":
                    row = db.execute(
                        "SELECT relative_path FROM content_unit WHERE id = ?",
                        (destination["destination_id"],),
                    ).fetchone()
                elif destination["destination_type"] == "scene":
                    row = db.execute(
                        "SELECT relative_path FROM scene_content WHERE scene_id = ?",
                        (destination["destination_id"],),
                    ).fetchone()
                else:
                    continue
                if row is None:
                    continue
                found = True
                path = project / row["relative_path"]
                if path.is_file():
                    persisted = path.read_text(encoding="utf-8")
                    if hashlib.sha256(persisted.encode("utf-8")).hexdigest() == source_hash:
                        exact = True
                        break
                    expected, normalised = expected_import_policy_text(project, original)
                    if persisted == expected and normalised:
                        policy_matched += 1
                        policy_normalised_codepoints.update(normalised)
                        exact = True
                        break
            if exact:
                if persisted == original:
                    matched += 1
            elif not found:
                missing.append(source["source_document_id"])
            else:
                changed.append(source["source_document_id"])
                unexplained_changed += 1
        return {
            "source_items_with_body": body_items,
            "source_body_items_total": body_items,
            "manuscript_bodies_checked": manuscript_bodies,
            "exactly_preserved": matched,
            "exact_after_import_policy": matched + policy_matched,
            "matched_after_safe_policy_normalisation": policy_matched,
            "policy_normalised_codepoints": dict(sorted(policy_normalised_codepoints.items())),
            "unexplained_changed_body_count": unexplained_changed,
            "research_bodies_checked": research_checked,
            "research_bodies_exactly_preserved": research_matched,
            "trash_bodies_intentionally_excluded": excluded_trash,
            "missing_destination_count": len(missing),
            "changed_body_count": len(changed),
            "missing_source_ids": missing,
            "changed_source_ids": changed,
        }
    finally:
        db.close()


def expected_import_policy_text(project: pathlib.Path, source: str) -> tuple[str, collections.Counter[str]]:
    """Apply only documented, unambiguous normalisations for fidelity checks.

    This is a test oracle for the approved input-policy contract, not a
    production normaliser. It deliberately leaves code regions and ambiguous
    script/typography characters untouched so the production implementation
    must match without broad text cleanup.
    """
    import sqlite3
    import tomllib

    language = "en-GB"
    policy = "normalise"
    database = project / "story.db"
    if database.is_file():
        db = sqlite3.connect(database)
        try:
            columns = {row[1] for row in db.execute('PRAGMA table_info("project")')}
            if "language_code" in columns:
                row = db.execute("SELECT language_code FROM project WHERE singleton = 1").fetchone()
                if row and row[0]:
                    language = row[0]
        finally:
            db.close()
    policy_path = project / ".writers-ide/unicode-hygiene.toml"
    if policy_path.is_file():
        with policy_path.open("rb") as source_file:
            config = tomllib.load(source_file)
        settings = config.get("policy", {})
        primary = language.split("-", 1)[0].lower()
        overrides = {key.lower(): value for key, value in settings.get("language_overrides", {}).items()}
        policy = overrides.get(language, overrides.get(primary, settings.get("default", "normalise")))
    if policy != "normalise":
        return source, collections.Counter()

    protected = _markdown_code_ranges(source)
    french = language.split("-", 1)[0].lower() == "fr"
    zero_width_space_may_be_semantic = language.split("-", 1)[0].lower() in {
        "th", "lo", "km", "my", "zh", "ja"
    }
    changes: collections.Counter[str] = collections.Counter()
    output = []
    protected_index = 0
    line_prefix_is_nonbreaking_indent = True
    index = 0
    while index < len(source):
        character = source[index]
        while protected_index < len(protected) and protected[protected_index][1] <= index:
            protected_index += 1
        if protected_index < len(protected) and protected[protected_index][0] <= index < protected[protected_index][1]:
            output.append(character)
            index += 1
            continue
        replacement = None
        if character == "\r":
            if index + 1 < len(source) and source[index + 1] == "\n":
                replacement = "\n"
                changes["U+000D U+000A"] += 1
                output.append(replacement)
                line_prefix_is_nonbreaking_indent = True
                index += 2
                continue
            else:
                changes["U+000D"] += 1
                output.append("\n")
                line_prefix_is_nonbreaking_indent = True
                index += 1
                continue
        elif character == "\n":
            output.append(character)
            line_prefix_is_nonbreaking_indent = True
            index += 1
            continue
        elif character in "\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u202f\u205f":
            previous = source[index - 1] if index else None
            following = source[index + 1] if index + 1 < len(source) else None
            french_layout = french and character in "\u00a0\u202f" and (
                previous == "«" or following in ";:?!»"
            )
            semantic_indentation = character == "\u00a0" and line_prefix_is_nonbreaking_indent
            if not french_layout and not semantic_indentation:
                replacement = " "
        elif character in "\u200b\u2060\ufeff" and not (
            character == "\u200b" and zero_width_space_may_be_semantic
        ):
            replacement = ""
        if replacement is None:
            output.append(character)
        else:
            key = f"U+{ord(character):04X}"
            changes[key] += 1
            output.append(replacement)
        line_prefix_is_nonbreaking_indent = (
            character == "\u00a0"
            and line_prefix_is_nonbreaking_indent
            and replacement is None
        )
        index += 1
    return "".join(output), changes


def _markdown_code_ranges(text: str) -> list[tuple[int, int]]:
    """Return Markdown code ranges protected from automatic whitespace edits."""
    ranges: list[tuple[int, int]] = []
    offset = 0
    fence: tuple[str, int] | None = None
    for line in text.splitlines(keepends=True):
        content = line.rstrip("\r\n")
        if fence:
            ranges.append((offset, offset + len(content)))
            marker, length = fence
            close = re.match(r"^ {0,3}(`+|~+)\s*$", content)
            if close and close.group(1)[0] == marker and len(close.group(1)) >= length:
                fence = None
        else:
            opening = re.match(r"^ {0,3}(`{3,}|~{3,})", content)
            if opening:
                fence = (opening.group(1)[0], len(opening.group(1)))
                ranges.append((offset, offset + len(content)))
            elif content.startswith("\t") or content.startswith("    "):
                ranges.append((offset, offset + len(content)))
            else:
                for match in re.finditer(r"(`+)(.*?)\1", content):
                    ranges.append((offset + match.start(), offset + match.end()))
        offset += len(line)
    return ranges


def compare_tokens(reference: dict, generated: dict) -> dict:
    left, right = reference.pop("tokens_private"), generated.pop("tokens_private")
    matcher = difflib.SequenceMatcher(a=left, b=right, autojunk=True)
    equal = sum(block.size for block in matcher.get_matching_blocks())
    left_counts, right_counts = collections.Counter(left), collections.Counter(right)
    return {
        "reference_tokens": len(left),
        "generated_tokens": len(right),
        "ordered_matching_tokens": equal,
        "missing_token_instances": sum((left_counts - right_counts).values()),
        "additional_token_instances": sum((right_counts - left_counts).values()),
        "sequence_similarity": round(matcher.ratio(), 6),
    }


def parse_scrivener_profile_listing(output: str) -> list[dict[str, object]]:
    """Parse the CLI's stable tabular imported-profile inventory.

    Profile warnings are retained as a count only. The CLI writes warning
    details to stderr, and the regression report does not need to duplicate
    content-bearing diagnostic text.
    """
    profiles: list[dict[str, object]] = []
    for line_number, line in enumerate(output.splitlines(), 1):
        if not line.strip():
            continue
        fields = line.split("\t")
        if len(fields) != 3 or not fields[0].strip() or not fields[1].strip():
            raise ValueError(f"invalid Scrivener profile listing row {line_number}")
        warning_match = re.fullmatch(r"(\d+) warning\(s\)", fields[2].strip())
        if warning_match is None:
            raise ValueError(f"invalid Scrivener profile warning count on row {line_number}")
        profiles.append({
            "source_format_id": fields[0].strip(),
            "assembly_id": fields[1].strip(),
            "warning_count": int(warning_match.group(1)),
        })
    return profiles


def epubcheck_result(command: list[str] | None, path: pathlib.Path, *, env: dict[str, str]) -> dict:
    if command is None:
        return {"status": "unavailable", "errors": None, "warnings": None}
    checked = subprocess.run(
        [*command, str(path)], env=env, text=True, capture_output=True
    )
    output = f"{checked.stdout}\n{checked.stderr}"
    summary = re.search(
        r"Messages:\s*(\d+) fatals?\s*/\s*(\d+) errors?\s*/\s*(\d+) warnings?\s*/\s*(\d+) infos?",
        output,
    )
    codes = collections.Counter(re.findall(r"(?:ERROR|FATAL)\(([A-Z]+-\d+)\)", output))
    no_errors = summary is not None and int(summary.group(1)) == 0 and int(summary.group(2)) == 0
    return {
        "status": "passed" if checked.returncode == 0 and no_errors else "failed",
        "exit_code": checked.returncode,
        "fatal_count": int(summary.group(1)) if summary else None,
        "errors": int(summary.group(2)) if summary else None,
        "warnings": int(summary.group(3)) if summary else None,
        "info_count": int(summary.group(4)) if summary else None,
        "diagnostic_codes": dict(sorted(codes.items())),
        "diagnostics_local": output.strip(),
    }


def epubcheck_command() -> list[str] | None:
    path = shutil.which("epubcheck")
    if path is None:
        return None
    resolved = pathlib.Path(path).resolve()
    return ["java", "-jar", str(resolved)] if zipfile.is_zipfile(resolved) else [path]


def compare_publication_structure(reference: dict, generated: dict) -> dict:
    fields = (
        "spine_documents", "paragraph_count", "list_items", "table_rows",
        "table_cells", "bold_elements", "italic_elements", "images", "links",
        "preformatted_blocks", "code_elements", "notes", "navigation_links",
        "navigation_text_sha256", "metadata", "css_summary",
    )
    differences = {}
    for field in fields:
        if reference.get(field) != generated.get(field):
            differences[field] = {
                "reference": reference.get(field),
                "generated": generated.get(field),
            }
    reference_assets = collections.Counter(reference.get("image_asset_sha256", []))
    generated_assets = collections.Counter(generated.get("image_asset_sha256", []))
    if reference_assets != generated_assets:
        differences["image_assets"] = {
            "missing_hash_count": sum((reference_assets - generated_assets).values()),
            "additional_hash_count": sum((generated_assets - reference_assets).values()),
        }
    reference_pixels = collections.Counter(reference.get("decoded_image_sha256", []))
    generated_pixels = collections.Counter(generated.get("decoded_image_sha256", []))
    if reference_pixels != generated_pixels:
        differences["decoded_image_assets"] = {
            "missing_hash_count": sum((reference_pixels - generated_pixels).values()),
            "additional_hash_count": sum((generated_pixels - reference_pixels).values()),
        }
    reference_navigation = [
        (entry.get("level"), unicodedata.normalize("NFC", entry.get("label", "")))
        for entry in reference.get("navigation_entries", [])
    ]
    generated_navigation = [
        (entry.get("level"), unicodedata.normalize("NFC", entry.get("label", "")))
        for entry in generated.get("navigation_entries", [])
    ]
    nav_matcher = difflib.SequenceMatcher(
        a=reference_navigation, b=generated_navigation, autojunk=False
    )
    nav_equal = sum(block.size for block in nav_matcher.get_matching_blocks())
    if reference_navigation != generated_navigation:
        differences["navigation_sequence"] = {
            "reference_entries": len(reference_navigation),
            "generated_entries": len(generated_navigation),
            "ordered_matching_entries": nav_equal,
            "sequence_similarity": round(nav_matcher.ratio(), 6),
        }
    if reference.get("missing_image_references") != generated.get("missing_image_references"):
        differences["missing_image_references"] = {
            "reference": reference.get("missing_image_references"),
            "generated": generated.get("missing_image_references"),
        }
    return differences


def regression_acceptance(books: dict[str, dict], epubcheck_version: str | None) -> str:
    compiled = [report["compile"]["epubcheck"] for report in books.values() if "compile" in report]
    if not compiled:
        return "not validated; no publication artifacts were compiled"
    if not epubcheck_version or any(check.get("status") == "unavailable" for check in compiled):
        return "provisional; EPUBCheck unavailable for one or more generated publications"
    if any(check.get("status") != "passed" or check.get("errors", 0) for check in compiled):
        return "provisional; generated EPUB validation failed or returned an incomplete result"
    if any(check.get("warnings", 0) for check in compiled):
        return "provisional; generated EPUBCheck warnings require investigation"
    scope = "all three generated EPUBs pass EPUBCheck" if len(compiled) == len(BOOKS) else "targeted generated EPUB passes EPUBCheck"
    return f"provisional; {scope}; discrepancy triage and human review remain"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixture-root", type=pathlib.Path, default=pathlib.Path("fixtures"))
    parser.add_argument("--generated-root", type=pathlib.Path, default=pathlib.Path("generated"))
    parser.add_argument("--reports-root", type=pathlib.Path, default=pathlib.Path("reports"))
    parser.add_argument("--book", choices=["all", *BOOKS], default="all")
    parser.add_argument("--phase", choices=["inspect", "import", "compile", "full"], default="full")
    parser.add_argument("--project-root", type=pathlib.Path, help="Existing imported-project root for --phase compile")
    parser.add_argument("--baseline-summary", type=pathlib.Path, help="Compare with a previous local WIDE run summary")
    parser.add_argument("--run-id", help="Private report/output directory name; defaults to UTC timestamp")
    args = parser.parse_args()

    root = pathlib.Path(__file__).resolve().parents[1]
    fixture_root = (root / args.fixture_root).resolve() if not args.fixture_root.is_absolute() else args.fixture_root
    generated_root = (root / args.generated_root).resolve() if not args.generated_root.is_absolute() else args.generated_root
    reports_root = (root / args.reports_root).resolve() if not args.reports_root.is_absolute() else args.reports_root
    run_id = args.run_id or dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    if pathlib.Path(run_id).name != run_id or run_id in {".", ".."}:
        parser.error("--run-id must be a single directory name")
    run_generated = generated_root / run_id
    run_reports = reports_root / run_id
    run_generated.mkdir(parents=True, exist_ok=False)
    run_reports.mkdir(parents=True, exist_ok=False)

    check = subprocess.run(["sha256sum", "--quiet", "-c", "SHA256SUMS"], cwd=fixture_root)
    if check.returncode:
        raise RuntimeError("fixture SHA-256 manifest failed; refusing to start regression run")
    for relative_source, relative_reference, _ in BOOKS.values():
        if not (fixture_root / relative_source).is_dir() or not (fixture_root / relative_reference).is_file():
            raise RuntimeError(f"configured Scrivener source or reference EPUB is unavailable under {fixture_root}")

    preferences = run_generated / "isolated-config"
    preferences.mkdir()
    env = os.environ.copy()
    env["XDG_CONFIG_HOME"] = str(preferences)
    env["CARGO_NET_OFFLINE"] = "true"
    run(["cargo", "build", "--offline", "-p", "writers-ide"], env=env)
    cli = root / "target/debug/writers-ide"
    selected = [args.book] if args.book != "all" else list(BOOKS)
    run_results = {
        "run_id": run_id,
        "timestamp_utc": dt.datetime.now(dt.timezone.utc).isoformat(),
        "commit": run(["git", "rev-parse", "HEAD"], env=env).strip(),
        "working_tree_dirty": bool(run(["git", "status", "--porcelain"], env=env).strip()),
        "harness_sha256": hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),
        "python_version": platform.python_version(),
        "pillow_version": None,
        "epubcheck_version": None,
        "fixture_checksum": "passed",
        "phase": args.phase,
        "books": {},
    }
    epubcheck = epubcheck_command()
    try:
        import PIL
        run_results["pillow_version"] = PIL.__version__
    except ImportError:
        pass
    if epubcheck:
        version = subprocess.run([*epubcheck, "--version"], env=env, text=True, capture_output=True)
        version_output = (version.stdout or "") + (version.stderr or "")
        if re.search(r"EPUBCheck v\d", version_output):
            run_results["epubcheck_version"] = re.search(r"EPUBCheck v[^\s]+", version_output).group(0)
        else:
            run_results["epubcheck_version"] = "detected but unusable: " + (version.stderr.strip() or "version command failed")
            epubcheck = None
    baseline_summary = args.baseline_summary
    if baseline_summary is None:
        candidate = root / "baselines/current/summary.json"
        baseline_summary = candidate if candidate.is_file() else None
    if baseline_summary is not None and not baseline_summary.is_absolute():
        baseline_summary = root / baseline_summary
    previous = json.loads(baseline_summary.read_text(encoding="utf-8")) if baseline_summary else None
    run_results["baseline_summary"] = str(baseline_summary) if baseline_summary else None

    for book_id in selected:
        book_started = time.perf_counter()
        timings = {}
        relative_source, relative_reference, book_type = BOOKS[book_id]
        source = fixture_root / relative_source
        reference = fixture_root / relative_reference
        source_before = tree_fingerprint(source)
        report = {"book_type": book_type, "source_fingerprint_before": source_before}
        inventory_path = run_reports / f"{book_id}-inventory.json"
        inventory = None
        project = (
            ((root / args.project_root) if not args.project_root.is_absolute() else args.project_root)
            / f"{book_id}-project"
            if args.project_root
            else run_generated / f"{book_id}-project"
        )
        if args.phase in {"inspect", "import", "full"}:
            stage_started = time.perf_counter()
            inventory = json.loads(run([str(cli), "inspect-scrivener", str(source)], env=env))
            timings["inspect_seconds"] = round(time.perf_counter() - stage_started, 3)
            inventory_path.write_text(json.dumps(inventory, ensure_ascii=False, indent=2), encoding="utf-8")
            report["inventory"] = {
                "version": inventory["inventory"].get("format_version"),
                "creator": inventory["inventory"].get("creator"),
                "items": len(inventory["inventory"]["items"]),
                "proposed_unresolved_items": len(inventory["preview"]["unresolved_source_ids"]),
                "unsupported_warnings": len(inventory["preview"]["unsupported"]),
            }
            if args.phase == "inspect":
                run_results["books"][book_id] = report
                continue
        if args.phase in {"import", "full"}:
            stage_started = time.perf_counter()
            plan = make_plan(inventory["inventory"], book_type)
            mapping = run_reports / f"{book_id}-mapping.json"
            mapping.write_text(json.dumps(plan, ensure_ascii=False, indent=2), encoding="utf-8")
            import_out = run([str(cli), "import-scrivener", str(source), str(project), str(mapping), inventory["inventory"]["title"], f"--book-type={book_type}"], env=env)
            timings["import_seconds"] = round(time.perf_counter() - stage_started, 3)
            report["import_message"] = import_out.strip().splitlines()[-1] if import_out.strip() else "completed"
            report["project"] = str(project)
            report["persisted"] = project_text_counts(project)
            report["canonical_markdown_diagnostics"] = canonical_markdown_diagnostics(project)
            report["source_content_fidelity"] = verify_imported_source_content(project)
            import_report = project / "exports/scrivener-import-report.json"
            if import_report.exists():
                imported = json.loads(import_report.read_text(encoding="utf-8"))
                report["import_status"] = imported.get("import_run", {}).get("status")
                report["imported_scene_count"] = len(imported.get("imported_scene_ids", []))
        if args.phase in {"compile", "full"}:
            stage_started = time.perf_counter()
            if args.phase == "compile" and not args.project_root:
                raise RuntimeError("--phase compile requires --project-root pointing to previously imported projects")
            output = run_generated / f"{book_id}.epub"
            run([str(cli), "compile", str(project), "epub", str(output)], env=env)
            generated_semantics = epub_semantics(output)
            reference_semantics = epub_semantics(reference)
            generated_epubcheck = epubcheck_result(epubcheck, output, env=env)
            reference_epubcheck = epubcheck_result(epubcheck, reference, env=env)
            # Keep token arrays for the subsequent source-profile candidate
            # comparisons; compare_tokens consumes its input token fields.
            reference_semantics_for_profiles = copy.deepcopy(reference_semantics)
            semantic_diff = compare_tokens(reference_semantics, generated_semantics)
            structure_diff = compare_publication_structure(reference_semantics, generated_semantics)
            report["compile"] = {
                "path": str(output),
                "bytes": output.stat().st_size,
                "sha256": hashlib.sha256(output.read_bytes()).hexdigest(),
                "epubcheck": generated_epubcheck,
            }
            report["reference"] = {key: value for key, value in reference_semantics.items() if key != "tokens_private"}
            report["reference"]["epubcheck"] = reference_epubcheck
            report["generated"] = {key: value for key, value in generated_semantics.items() if key != "tokens_private"}
            report["semantic_comparison"] = semantic_diff
            report["publication_structure_differences"] = structure_diff
            if "canonical_markdown_diagnostics" not in report and project.is_dir():
                report["canonical_markdown_diagnostics"] = canonical_markdown_diagnostics(project)
            if "source_content_fidelity" not in report and project.is_dir():
                report["source_content_fidelity"] = verify_imported_source_content(project)
            report["detailed_publication_differences"] = detailed_epub_difference(
                reference_semantics,
                generated_semantics,
                report.get("source_content_fidelity"),
            )

            # A Scrivener import carries one edition profile per source compile
            # format. Comparing only the default WIDE compile to a historical
            # EPUB can conflate import loss with a different section layout,
            # heading policy, inclusion set or front/back matter selection.
            # Compile each stored profile as a candidate and report the
            # comparison without claiming that a historical EPUB is a known
            # match for any one source format.
            listing = run([str(cli), "scrivener-profiles", str(project)], env=env)
            profile_outputs = []
            for profile_index, profile in enumerate(parse_scrivener_profile_listing(listing)):
                source_format_id = str(profile["source_format_id"])
                relative_output = f"exports/regression/{run_id}-{profile_index}.epub"
                output_path = project / relative_output
                output_path.parent.mkdir(parents=True, exist_ok=True)
                profile_result: dict[str, object] = {
                    "source_format_id": source_format_id,
                    "assembly_id": profile["assembly_id"],
                    "stored_warning_count": profile["warning_count"],
                }
                compiled = subprocess.run(
                    [
                        str(cli), "scrivener-profile-compile", str(project),
                        source_format_id, "epub", relative_output, "--overwrite",
                    ],
                    env=env,
                    text=True,
                    capture_output=True,
                )
                if compiled.returncode:
                    profile_result["status"] = "compile-failed"
                    profile_result["failure"] = (
                        compiled.stderr[-4000:] if compiled.stderr
                        else compiled.stdout[-4000:] if compiled.stdout
                        else "compiler exited without diagnostic output"
                    )
                    profile_outputs.append(profile_result)
                    continue
                profile_semantics = epub_semantics(output_path)
                profile_check = epubcheck_result(epubcheck, output_path, env=env)
                profile_result.update({
                    "status": "compiled",
                    "path": str(output_path),
                    "bytes": output_path.stat().st_size,
                    "sha256": hashlib.sha256(output_path.read_bytes()).hexdigest(),
                    "epubcheck": profile_check,
                    "reference_candidate_comparison": compare_tokens(
                        copy.deepcopy(reference_semantics_for_profiles),
                        copy.deepcopy(profile_semantics),
                    ),
                    "publication_structure_differences": compare_publication_structure(
                        copy.deepcopy(reference_semantics),
                        copy.deepcopy(profile_semantics),
                    ),
                })
                profile_outputs.append(profile_result)
            report["scrivener_profile_compiles"] = {
                "comparison_status": "candidate-only; historical format mapping is unconfirmed",
                "profiles": profile_outputs,
            }
            if previous and book_id in previous.get("books", {}):
                old = previous["books"][book_id].get("generated")
                report["baseline_comparison"] = (
                    compare_publication_structure(old, generated_semantics)
                    if old else {"status": "previous baseline has no semantic record"}
                )
            timings["compile_and_compare_seconds"] = round(time.perf_counter() - stage_started, 3)
        source_after = tree_fingerprint(source)
        report["source_unchanged"] = source_before == source_after
        report["source_fingerprint_after"] = source_after
        if not report["source_unchanged"]:
            raise RuntimeError(f"source Scrivener project changed during read-only test: {book_id}")
        timings["total_seconds"] = round(time.perf_counter() - book_started, 3)
        report["timings_seconds"] = timings
        run_results["books"][book_id] = report

    run_results["acceptance"] = regression_acceptance(
        run_results["books"], run_results["epubcheck_version"]
    )
    json_path = run_reports / "summary.json"
    json_path.write_text(json.dumps(run_results, ensure_ascii=False, indent=2), encoding="utf-8")
    lines = [f"# Private real-manuscript regression — {run_id}", "", f"Commit: `{run_results['commit']}`", "", "Fixture SHA-256: passed", ""]
    for book_id, report in run_results["books"].items():
        lines.extend([f"## {book_id}", "", f"- Import: {report.get('import_status', 'not run')}", f"- Source unchanged: {report.get('source_unchanged', 'not checked')}"])
        if "compile" in report:
            generated_check = report["compile"]["epubcheck"]
            reference_check = report["reference"].get("epubcheck", {})
            lines.append(
                f"- Generated EPUBCheck: {generated_check.get('status')}; "
                f"{generated_check.get('errors')} errors, {generated_check.get('warnings')} warnings"
            )
            lines.append(
                f"- Reference EPUBCheck: {reference_check.get('status')}; "
                f"{reference_check.get('errors')} errors, {reference_check.get('warnings')} warnings"
            )
        fidelity = report.get("source_content_fidelity")
        if fidelity:
            lines.append(
                f"- Source bodies: {fidelity['source_body_items_total']} total; "
                f"{fidelity['exactly_preserved']}/{fidelity['manuscript_bodies_checked']} "
                "manuscript bodies raw-exact; "
                f"{fidelity.get('matched_after_safe_policy_normalisation', 0)} "
                "matched after configured safe normalisation; "
                f"{fidelity.get('unexplained_changed_body_count', fidelity['changed_body_count'])} "
                "unexplained changes; "
                f"{fidelity['research_bodies_exactly_preserved']}/"
                f"{fidelity['research_bodies_checked']} research bodies exact; "
                f"{fidelity['trash_bodies_intentionally_excluded']} Trash bodies excluded"
            )
        if "semantic_comparison" in report:
            diff = report["semantic_comparison"]
            lines.extend([f"- Reference/generated text tokens: {diff['reference_tokens']} / {diff['generated_tokens']}", f"- Missing/additional token instances: {diff['missing_token_instances']} / {diff['additional_token_instances']}", f"- Ordered sequence similarity: {diff['sequence_similarity']}"])
        lines.append("")
    lines.append("Status: provisional; a passing process exit is not a fidelity acceptance result.")
    (run_reports / "summary.md").write_text("\n".join(lines), encoding="utf-8")
    print(f"Private regression reports: {run_reports}")
    print(f"Generated projects and EPUBs: {run_generated}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:  # keep report paths and errors visible without emitting manuscript text
        print(f"real-manuscript regression failed: {exc}", file=sys.stderr)
        raise SystemExit(1)
