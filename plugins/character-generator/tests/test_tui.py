"""P1-16: TUI keyboard-only operations (Textual pilot test).

Uses Textual's App harness to run the app headless and exercise the key
bindings, focus and menus without a real terminal. Regression tests for the
F2-F6 function-key bindings were added after UAT defect CG-001.
"""

from __future__ import annotations

import pytest

from character_generator.tui.app import CharacterGeneratorApp
from character_generator.tui.app import InputScreen, AlternativesScreen


@pytest.mark.asyncio
async def test_app_mounts_and_has_bindings():
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        # App mounts with a session and at least one generated character.
        assert app.session is not None
        assert len(app.session.characters) >= 1
        # A character name header widget is present.
        assert app.query_one("#char-name") is not None


@pytest.mark.asyncio
async def test_new_character_binding():
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        before = len(app.session.characters)
        await pilot.press("ctrl+n")
        assert len(app.session.characters) == before + 1


@pytest.mark.asyncio
async def test_undo_redo_bindings():
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        entity = app.session.get_character()
        prior = entity.attributes.get("nickname")
        prior_value = prior.value if prior is not None and prior.is_set else None
        # Make an edit via the session, then undo via binding.
        app.session.set_value("nickname", "Testy", entity.id)
        assert entity.attributes["nickname"].value == "Testy"
        await pilot.press("ctrl+z")
        # Undo restores the pre-edit state.
        after = entity.attributes.get("nickname")
        after_value = after.value if after is not None and after.is_set else None
        assert after_value == prior_value


@pytest.mark.asyncio
async def test_undo_redo_full_sequence_via_keyboard():
    """CG-005: edit → Ctrl+Z → Ctrl+Y restores the edited value (real keypresses)."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        entity = app.session.get_character()
        app.session.set_value("nickname", "AAA", entity.id)
        app.session.set_value("nickname", "BBB", entity.id)
        assert entity.attributes["nickname"].value == "BBB"
        await pilot.press("ctrl+z")
        assert entity.attributes["nickname"].value == "AAA"
        await pilot.press("ctrl+y")
        assert entity.attributes["nickname"].value == "BBB"
        # Redo history should now be empty (nothing to redo after redo).
        await pilot.press("ctrl+y")
        assert entity.attributes["nickname"].value == "BBB"


@pytest.mark.asyncio
async def test_regenerate_all_binding():
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        entity = app.session.get_character()
        before = {k: v.value for k, v in entity.attributes.items() if k != "_seed"}
        await pilot.press("f6")
        # Should still have a valid character (values may change).
        assert app.session.get_character() is not None


@pytest.mark.asyncio
async def test_footer_and_menu_present():
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        footer = app.query_one("Footer")
        assert footer is not None


# -- CG-001 regression tests: function-key bindings -------------------------


@pytest.mark.asyncio
async def test_selected_attr_id_uses_supported_api():
    """The row-selection helper must not reference the removed cursor_row_key."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        table = app.query_one("#table")
        assert table.row_count > 0
        assert not hasattr(table, "cursor_row_key")
        # Selected attr should be the first row (given_name) by default.
        assert app._selected_attr_id() == "given_name"


@pytest.mark.asyncio
async def test_f4_toggle_lock_binding():
    """Pressing F4 toggles the lock on the selected attribute (CG-001)."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        table = app.query_one("#table")
        table.focus()
        await pilot.pause()
        entity = app.session.get_character()
        aid = app._selected_attr_id()
        assert aid is not None
        before = entity.attributes[aid].locked
        await pilot.press("f4")
        assert entity.attributes[aid].locked is not before
        # No extra screens should be opened by F4.
        assert len(app.screen_stack) == 1


@pytest.mark.asyncio
async def test_f2_edit_binding():
    """Pressing F2 opens the edit dialog for the selected attribute."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        table = app.query_one("#table")
        table.focus()
        await pilot.pause()
        await pilot.press("f2")
        assert isinstance(app.screen, InputScreen)


@pytest.mark.asyncio
async def test_f3_generate_field_binding():
    """Pressing F3 regenerates the selected field without crashing."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        table = app.query_one("#table")
        table.focus()
        await pilot.pause()
        aid = app._selected_attr_id()
        # Unlock so regeneration is permitted.
        app.session.set_lock(aid, False)
        await pilot.press("f3")
        # Field still present and no crash.
        assert app._selected_attr_id() == aid


@pytest.mark.asyncio
async def test_f5_alternatives_binding():
    """Pressing F5 opens the alternatives dialog for the selected attribute."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        table = app.query_one("#table")
        table.focus()
        await pilot.pause()
        await pilot.press("f5")
        assert isinstance(app.screen, AlternativesScreen)


@pytest.mark.asyncio
async def test_f6_regenerate_all_binding():
    """Pressing F6 regenerates all unlocked fields without crashing."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        table = app.query_one("#table")
        table.focus()
        await pilot.pause()
        entity = app.session.get_character()
        await pilot.press("f6")
        assert app.session.get_character() is entity


@pytest.mark.asyncio
async def test_empty_table_graceful():
    """Actions on an empty table must not crash (CG-001 item 5)."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        table = app.query_one("#table")
        table.clear()
        assert table.row_count == 0
        assert app._selected_attr_id() is None
        # None of these should raise.
        app.action_toggle_lock()
        app.action_edit_field()
        app.action_generate_field()
        app.action_alternatives()


@pytest.mark.asyncio
async def test_missing_selection_graceful():
    """A missing/invalid cursor selection must return None, not crash."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        # Monkeyshade cursor_row to an out-of-range value.
        table = app.query_one("#table")
        # Clearing rows makes any cursor index invalid; helper returns None.
        table.clear()
        assert app._selected_attr_id() is None


@pytest.mark.asyncio
async def test_personality_framework_selection():
    """F7 opens the framework selector; personality categories appear."""
    from character_generator.tui.app import FrameworkScreen

    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        # App generates personality frameworks by default.
        entity = app.session.get_character()
        assert "mbti_type" in entity.attributes or "openness" in entity.attributes
        # Open the framework selector.
        await pilot.press("f7")
        await pilot.pause()
        assert isinstance(app.screen, FrameworkScreen)
        # Confirm without change.
        await pilot.press("enter")
        await pilot.pause()


@pytest.mark.asyncio
async def test_new_problem_and_variant_bindings():
    """F8 creates a problem; F9 creates a variant (Phase 3)."""
    app = CharacterGeneratorApp()
    async with app.run_test() as pilot:
        entity = app.session.get_character()
        before = len(app.session.narrative_entities(entity.id))
        # F8 creates a narrative problem entity.
        await pilot.press("f8")
        problems = app.session.narrative_entities(entity.id)
        assert len(problems) == before + 1
        # F9 creates a variant.
        before_chars = len(app.session.characters)
        await pilot.press("f9")
        assert len(app.session.characters) == before_chars + 1
