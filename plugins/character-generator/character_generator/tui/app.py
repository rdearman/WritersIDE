"""Textual application: keyboard-first dossier workspace (specification §13).

The TUI reuses the same :class:`~character_generator.service.Session` engine as
the CLI; it contains no generation or validation logic of its own.

Keyboard conventions (spec §13.5):

- ``Ctrl+N`` / ``Insert``  — new character
- ``Ctrl+D`` / ``Delete``  — delete character (with confirmation)
- ``Ctrl+S``               — save
- ``Ctrl+O``               — open
- ``Ctrl+Z``               — undo
- ``Ctrl+Y``               — redo
- ``Ctrl+F``               — search fields
- ``F2``                   — edit selected attribute
- ``F3``                   — generate selected attribute
- ``F4``                   — toggle lock
- ``F5``                   — show alternatives
- ``F6``                   — regenerate all (unlocked)
- ``Escape``               — cancel / close dialog
"""

from __future__ import annotations

import os
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from textual import on
from textual.app import App, ComposeResult
from textual.binding import Binding
from textual.containers import Horizontal, Vertical, VerticalScroll
from textual.screen import ModalScreen, Screen
from textual.widgets import (
    Button,
    DataTable,
    Footer,
    Header,
    Input,
    Label,
    ListItem,
    ListView,
    Static,
)
from ..bootstrap import create_session
from ..models.entity import Entity
from ..models.project import GenerationProfile
from ..models.units import format_measurement
from ..persistence.export import export_json, export_markdown, export_plain_text
from ..persistence.store import ProjectStore
from ..service.session import Session

BINDINGS = [
    Binding("ctrl+n", "new_character", "New", priority=True),
    Binding("insert", "new_character", "New", priority=True),
    Binding("delete", "delete_character", "Delete", priority=True),
    Binding("ctrl+s", "save", "Save", priority=True),
    Binding("ctrl+o", "open", "Open", priority=True),
    Binding("ctrl+z", "undo", "Undo", priority=True),
    Binding("ctrl+y", "redo", "Redo", priority=True),
    Binding("ctrl+f", "search", "Search", priority=True),
    Binding("f2", "edit_field", "Edit", priority=True),
    Binding("f3", "generate_field", "Gen Field", priority=True),
    Binding("f4", "toggle_lock", "Lock", priority=True),
    Binding("f5", "alternatives", "Alt", priority=True),
    Binding("f6", "regenerate_all", "Regen", priority=True),
    Binding("f7", "personality_frameworks", "Frameworks", priority=True),
    Binding("f8", "new_problem", "Problem", priority=True),
    Binding("f9", "new_variant", "Variant", priority=True),
    Binding("escape", "escape", "Cancel", priority=True),
    Binding("ctrl+e", "export", "Export", priority=True),
    Binding("f10", "menu", "Menu", priority=True),
    Binding("ctrl+d", "duplicate", "Dup", priority=True),
]

FRAMEWORKS = [
    ("mbti", "Myers-Briggs-style (16 types)"),
    ("bigfive", "Big Five / OCEAN (0-100)"),
    ("hexaco", "HEXACO (0-100)"),
    ("enneagram", "Enneagram (9 types)"),
    ("dark_triad", "Dark Triad (0-100)"),
    ("temperaments", "Four Temperaments"),
]


class FrameworkScreen(ModalScreen[list[str]]):
    """Select which personality frameworks to generate (Phase 2)."""

    def __init__(self, selected: list[str]) -> None:
        super().__init__()
        self.selected = set(selected)

    def compose(self) -> ComposeResult:
        with Vertical(id="framework-box"):
            yield Label("Select personality frameworks (F7 toggles, Enter to confirm)",
                        id="fw-title")
            yield ListView(id="fw-list")
            with Horizontal():
                yield Button("Confirm", variant="primary", id="fw-ok")
                yield Button("Cancel", id="fw-cancel")

    def on_mount(self) -> None:
        list_view = self.query_one("#fw-list", ListView)
        for key, label in FRAMEWORKS:
            prefix = "[X]" if key in self.selected else "[ ]"
            list_view.append(ListItem(Label(f"{prefix} {label}")))

    def on_list_view_selected(self, event: ListView.Selected) -> None:
        index = self.query_one("#fw-list", ListView).index
        key = FRAMEWORKS[index][0]
        if key in self.selected:
            self.selected.discard(key)
        else:
            self.selected.add(key)
        self._refresh_list()

    def _refresh_list(self) -> None:
        list_view = self.query_one("#fw-list", ListView)
        list_view.clear()
        for key, label in FRAMEWORKS:
            prefix = "[X]" if key in self.selected else "[ ]"
            list_view.append(ListItem(Label(f"{prefix} {label}")))

    def on_button_pressed(self, event: Button.Pressed) -> None:
        if event.button.id == "fw-ok":
            self.dismiss(sorted(self.selected))
        else:
            self.dismiss(None)


class ConfirmScreen(ModalScreen[bool]):
    """A simple yes/no confirmation dialog."""

    def __init__(self, message: str) -> None:
        super().__init__()
        self.message = message

    def compose(self) -> ComposeResult:
        with Vertical(id="confirm-box"):
            yield Label(self.message, id="confirm-message")
            with Horizontal():
                yield Button("Yes", variant="error", id="confirm-yes")
                yield Button("No", variant="primary", id="confirm-no")

    def on_button_pressed(self, event: Button.Pressed) -> None:
        if event.button.id == "confirm-yes":
            self.dismiss(True)
        else:
            self.dismiss(False)


class InputScreen(ModalScreen[str | None]):
    """A single-line text input dialog."""

    def __init__(self, title: str, initial: str = "") -> None:
        super().__init__()
        self.title = title
        self.initial = initial

    def compose(self) -> ComposeResult:
        with Vertical(id="input-box"):
            yield Label(self.title, id="input-title")
            yield Input(value=self.initial, id="input-field")
            with Horizontal():
                yield Button("OK", variant="primary", id="input-ok")
                yield Button("Cancel", id="input-cancel")

    def on_mount(self) -> None:
        self.query_one("#input-field", Input).focus()

    def on_button_pressed(self, event: Button.Pressed) -> None:
        if event.button.id == "input-ok":
            self.dismiss(self.query_one("#input-field", Input).value)
        else:
            self.dismiss(None)

    def on_input_submitted(self, event: Input.Submitted) -> None:
        self.dismiss(event.value)


class AlternativesScreen(ModalScreen[None]):
    """Show alternative candidate values for the selected field."""

    def __init__(self, session: Session, entity_id: str, attr_id: str) -> None:
        super().__init__()
        self.session = session
        self.entity_id = entity_id
        self.attr_id = attr_id
        self.candidates: list[Any] = []

    def compose(self) -> ComposeResult:
        with Vertical(id="alt-box"):
            yield Label(f"Alternatives for {self.attr_id}", id="alt-title")
            yield ListView(id="alt-list")
            with Horizontal():
                yield Button("Accept", variant="primary", id="alt-accept", disabled=True)
                yield Button("More", id="alt-more")
                yield Button("Cancel", id="alt-cancel")

    def on_mount(self) -> None:
        self._load()

    def _load(self) -> None:
        candidates, exhausted = self.session.alternatives(
            self.attr_id, count=10, entity_id=self.entity_id)
        self.candidates = candidates
        list_view = self.query_one("#alt-list", ListView)
        list_view.clear()
        for value in candidates:
            list_view.append(ListItem(Label(str(value))))

    @on(ListView.Selected)
    def on_select(self, event: ListView.Selected) -> None:
        self.query_one("#alt-accept", Button).disabled = False
        self.selected = event.item

    def on_button_pressed(self, event: Button.Pressed) -> None:
        if event.button.id == "alt-accept":
            list_view = self.query_one("#alt-list", ListView)
            if list_view.index is not None and 0 <= list_view.index < len(self.candidates):
                value = self.candidates[list_view.index]
                self.session.accept_alternative(self.attr_id, value, self.entity_id)
            self.dismiss(None)
        elif event.button.id == "alt-more":
            self._load()
        else:
            self.dismiss(None)


class CharacterGeneratorApp(App[None]):
    """Main dossier workspace."""

    TITLE = "Character Generator"
    CSS = """
    Screen { layout: horizontal; }
    #sidebar { width: 24; border-right: solid $primary; }
    #sidebar ListView { height: 1fr; }
    #content { width: 1fr; }
    #char-name { text-style: bold; height: 3; }
    #meta { height: 1; color: $text-muted; }
    #table { height: 1fr; }
    #status { height: 1; color: $text-muted; }
    #confirm-box, #input-box, #alt-box {
        width: 60; height: auto; margin: 5 8; padding: 1 2;
        border: round $primary; background: $surface;
    }
    #alt-box { height: 80%; }
    #alt-list { height: 1fr; }
    """

    BINDINGS = BINDINGS

    def __init__(self, home: str | None = None, schema_id: str = "basic") -> None:
        super().__init__()
        self.home = home
        self.schema_id = schema_id
        self.session: Session | None = None
        self.current_path: Path | None = None
        self.selected_attr: str | None = None
        self.imperial: bool = False
        self.frameworks: list[str] = ["bigfive", "mbti", "enneagram", "temperaments"]

    # -- lifecycle ----------------------------------------------------------

    def on_mount(self) -> None:
        self.session = create_session(base_dir=self.home, schema_id=self.schema_id)
        self._ensure_character()
        self._refresh()

    def _ensure_character(self) -> None:
        assert self.session is not None
        if not self.session.characters:
            entity = self.session.create_character()
            profile = GenerationProfile(depth="standard", frameworks=self.frameworks)
            self.session.generate_character(entity.id, profile)
        if self.session.current_character_id is None:
            self.session.current_character_id = self.session.characters[0].id

    def _current_entity(self) -> Entity:
        assert self.session is not None
        return self.session.get_character()

    # -- rendering ----------------------------------------------------------

    def _refresh(self) -> None:
        if self.session is None:
            return
        self._refresh_sidebar()
        self._refresh_table()
        self._refresh_header()

    def _refresh_sidebar(self) -> None:
        assert self.session is not None
        sidebar = self.query_one("#sidebar-list", ListView)
        sidebar.clear()
        for cat in self.session.schema.ordered_categories():
            sidebar.append(ListItem(Label(cat.label)))
        self.query_one("#sidebar-list", ListView).border_title = "Categories"

    def _refresh_header(self) -> None:
        assert self.session is not None
        entity = self._current_entity()
        full = entity.attributes.get("full_name")
        name = full.value if full is not None and full.is_set else "(unnamed)"
        profile = self.session._profile_of(entity)
        self.query_one("#char-name", Static).update(str(name))
        self.query_one("#meta", Static).update(
            f"{profile.genre} | {profile.locale or '?'} | {profile.setting_year or '?'} | "
            f"{profile.depth} | seed {entity.attributes.get('_seed').value if entity.attributes.get('_seed') else '?'}")

    def _refresh_table(self) -> None:
        assert self.session is not None
        entity = self._current_entity()
        table = self.query_one("#table", DataTable)
        table.clear(columns=True)
        table.add_columns("Attribute", "Value", "Locked", "Stale")
        for cat in self.session.schema.ordered_categories():
            for attr in self.session.schema.attributes_in_category(cat.id):
                state = entity.attributes.get(attr.id)
                value = state.value if state is not None and state.is_set else "—"
                if attr.unit is not None and isinstance(value, (int, float)):
                    unit = self._display_unit(attr)
                    value = format_measurement(value, unit, attr.precision)
                elif isinstance(value, list):
                    value = ", ".join(str(v) for v in value)
                elif isinstance(value, dict) and "description" in value:
                    # Structured-entity interpretation: "Label — description".
                    label = value.get("label", "")
                    description = value.get("description", "")
                    value = f"{label} — {description}" if label else description
                locked = "L" if state is not None and state.locked else ""
                stale = "!" if state is not None and state.stale else ""
                table.add_row(attr.label, str(value), locked, stale, key=attr.id)

    def _display_unit(self, attr) -> str | None:
        if not self.imperial or not attr.display_units:
            return attr.unit
        # Prefer an imperial display unit if available.
        imperial_pref = {"cm": "ft_in", "kg": "lb", "km": "mi"}
        return imperial_pref.get(attr.unit, attr.unit)

    def _selected_attr_id(self) -> str | None:
        """Return the attribute id of the currently selected table row.

        Uses the DataTable API supported by the installed Textual version
        (``cursor_row`` + ``ordered_rows``). Returns ``None`` when the table is
        empty or no row is selected, so callers can handle it gracefully.
        """
        table = self.query_one("#table", DataTable)
        if table.row_count == 0:
            return None
        cursor_row = table.cursor_row
        if cursor_row is None:
            return self.selected_attr
        ordered = table.ordered_rows
        if cursor_row < 0 or cursor_row >= len(ordered):
            return self.selected_attr
        key = ordered[cursor_row].key
        # RowKey wraps the string key we supplied in add_row(key=attr.id).
        value = getattr(key, "value", None)
        if value is None:
            return self.selected_attr
        return str(value)

    def _set_status(self, message: str) -> None:
        self.query_one("#status", Static).update(message)

    # -- actions ------------------------------------------------------------

    def action_new_character(self) -> None:
        assert self.session is not None
        entity = self.session.create_character()
        profile = GenerationProfile(depth="standard", frameworks=self.frameworks)
        self.session.generate_character(entity.id, profile)
        self._refresh()
        self._set_status("New character created")

    def action_delete_character(self) -> None:
        entity = self._current_entity()
        self.push_screen(
            ConfirmScreen(f"Delete character? This cannot be undone."),
            self._on_delete_confirm,
        )

    def _on_delete_confirm(self, confirmed: bool) -> None:
        if confirmed and self.session is not None:
            self.session.delete_character(self._current_entity().id)
            if not self.session.characters:
                self._ensure_character()
            self._refresh()
            self._set_status("Character deleted")

    def action_duplicate(self) -> None:
        assert self.session is not None
        self.session.duplicate_character()
        self._refresh()
        self._set_status("Character duplicated")

    def action_save(self) -> None:
        assert self.session is not None
        if self.current_path is None:
            self.push_screen(
                InputScreen("Save path:"),
                lambda path: self._save_to(path),
            )
        else:
            self._save_to(str(self.current_path))

    def _save_to(self, path: str | None) -> None:
        if not path:
            return
        store = ProjectStore()
        try:
            store.save(self.session.project, path)
            self.current_path = Path(path)
            self._set_status(f"Saved to {path}")
        except Exception as exc:  # noqa: BLE001 - surface to user
            self._set_status(f"Save failed: {exc}")

    def action_open(self) -> None:
        self.push_screen(InputScreen("Open path:"), self._open_from)

    def _open_from(self, path: str | None) -> None:
        if not path:
            return
        store = ProjectStore()
        try:
            project = store.load(path)
            self.session = self.session.__class__(
                schema=self.session.schema,
                registry=self.session.registry,
                rules=self.session.rules,
                project=project,
            )
            self.current_path = Path(path)
            self._ensure_character()
            self._refresh()
            self._set_status(f"Opened {path}")
        except Exception as exc:  # noqa: BLE001
            self._set_status(f"Open failed: {exc}")

    def action_undo(self) -> None:
        if self.session is not None and self.session.undo():
            self._refresh()
            self._set_status("Undone")
        else:
            self._set_status("Nothing to undo")

    def action_redo(self) -> None:
        if self.session is not None and self.session.redo():
            self._refresh()
            self._set_status("Redone")
        else:
            self._set_status("Nothing to redo")

    def action_search(self) -> None:
        self.push_screen(InputScreen("Search fields:"), self._search)

    def _search(self, query: str | None) -> None:
        if not query:
            return
        table = self.query_one("#table", DataTable)
        query = query.lower()
        for key in table.rows.keys():
            row = table.get_row(key)
            if query in str(row[0]).lower():
                # Move the cursor to the matching row by index (supported API).
                try:
                    index = table.get_row_index(key)
                except Exception:  # noqa: BLE001 - key not found; skip
                    continue
                table.move_cursor(row=index)
                break
        self._set_status(f"Search: {query}")

    def action_edit_field(self) -> None:
        attr_id = self._selected_attr_id()
        if attr_id is None:
            self._set_status("No field selected")
            return
        assert self.session is not None
        entity = self._current_entity()
        current = entity.attributes.get(attr_id)
        initial = str(current.value) if current is not None and current.is_set else ""
        self.push_screen(InputScreen(f"Edit {attr_id}:", initial), lambda value: self._edit_to(attr_id, value))

    def _edit_to(self, attr_id: str, value: str | None) -> None:
        if value is None or self.session is None:
            return
        try:
            self.session.set_value(attr_id, value, force=True)
            self._refresh()
            self._set_status(f"Edited {attr_id}")
        except Exception as exc:  # noqa: BLE001
            self._set_status(f"Edit failed: {exc}")

    def action_generate_field(self) -> None:
        attr_id = self._selected_attr_id()
        if attr_id is None or self.session is None:
            return
        try:
            self.session.regenerate_field(attr_id)
            self._refresh()
            self._set_status(f"Generated {attr_id}")
        except Exception as exc:  # noqa: BLE001
            self._set_status(f"Generation failed: {exc}")

    def action_toggle_lock(self) -> None:
        attr_id = self._selected_attr_id()
        if attr_id is None or self.session is None:
            return
        entity = self._current_entity()
        current = entity.attributes.get(attr_id)
        new_lock = not (current.locked if current is not None else False)
        self.session.set_lock(attr_id, new_lock)
        self._refresh()
        self._set_status(f"{attr_id} {'locked' if new_lock else 'unlocked'}")

    def action_alternatives(self) -> None:
        attr_id = self._selected_attr_id()
        if attr_id is None or self.session is None:
            return
        self.push_screen(
            AlternativesScreen(self.session, self._current_entity().id, attr_id),
            lambda _: (self._refresh(), self._set_status("Alternatives handled")),
        )

    def action_regenerate_all(self) -> None:
        if self.session is None:
            return
        self.session.regenerate_all()
        self._refresh()
        self._set_status("All unlocked fields regenerated")

    def action_export(self) -> None:
        if self.session is None:
            return
        entity = self._current_entity()
        self.push_screen(InputScreen("Export path (.json/.md/.txt):"), self._export_to)

    def _export_to(self, path: str | None) -> None:
        if not path or self.session is None:
            return
        entity = self._current_entity()
        path = Path(path)
        if path.suffix == ".json":
            text = export_json(self.session.project)
        elif path.suffix == ".md":
            text = export_markdown(entity, self.session.schema, project=self.session.project)
        else:
            text = export_plain_text(entity, self.session.schema, project=self.session.project)
        path.write_text(text, encoding="utf-8")
        self._set_status(f"Exported to {path}")

    def action_menu(self) -> None:
        self._set_status("Menu: Ctrl+S save, Ctrl+O open, Ctrl+E export, F2 edit, F3 gen, F4 lock, F5 alt, F6 regen, F7 frameworks, F8 problem, F9 variant")

    def action_new_problem(self) -> None:
        """Generate a new structured personal problem (Phase 3)."""
        if self.session is None:
            return
        entity = self._current_entity()
        problem = self.session.generate_personal_problem(entity.id)
        self._refresh()
        title = problem.attributes.get("title")
        self._set_status(f"New problem: {title.value if title else '(untitled)'}")

    def action_new_variant(self) -> None:
        """Create a named character variant (Phase 3)."""
        if self.session is None:
            return
        entity = self._current_entity()
        variant = self.session.create_variant(entity.id)
        self._refresh()
        self._set_status(f"Variant created: {variant.id[:8]}")

    def action_personality_frameworks(self) -> None:
        """Open the framework selection dialog (Phase 2)."""
        self.push_screen(
            FrameworkScreen(self.frameworks),
            self._on_frameworks_selected,
        )

    def _on_frameworks_selected(self, frameworks: list[str] | None) -> None:
        if frameworks is None:
            return
        self.frameworks = list(frameworks)
        self._set_status(f"Frameworks: {', '.join(self.frameworks) or 'none'}")
        # Regenerate personality fields for the current character.
        if self.session is not None and self.session.characters:
            entity = self._current_entity()
            profile = GenerationProfile(depth="standard", frameworks=self.frameworks)
            self.session.generate_character(entity.id, profile)
            self._refresh()

    def action_escape(self) -> None:
        # Escape is context-sensitive; at top level do nothing visible.
        self._set_status("")

    # -- compose ------------------------------------------------------------

    def compose(self) -> ComposeResult:
        yield Header()
        with Horizontal():
            with Vertical(id="sidebar"):
                yield ListView(id="sidebar-list")
            with Vertical(id="content"):
                yield Static("", id="char-name")
                yield Static("", id="meta")
                yield DataTable(id="table", cursor_type="row", zebra_stripes=True)
                yield Static("", id="status")
        yield Footer()


def run_app(home: str | None = None, schema_id: str = "basic") -> None:
    """Entry point: run the TUI."""
    CharacterGeneratorApp(home=home, schema_id=schema_id).run()
