import io
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from wide_plugin_api import (
    API_VERSION,
    ProtocolError,
    ai_generate,
    associate_characters_with_scene,
    create_character,
    create_character_batch,
    create_outline_batch,
    create_outline_items,
    convert_outline_subtree,
    duplicate_outline_subtree,
    update_character,
    create_outline_item,
    insert_text,
    move_outline_item,
    parse_request,
    active_scene,
    project_characters,
    project_outline,
    project_plotlines,
    project_relationships,
    replace_text,
    response,
    serve,
    selected_custom_metadata,
    set_character_relationship_batch,
    set_custom_metadata,
)


class PluginApiTests(unittest.TestCase):
    def setUp(self):
        self.request = {
            "api_version": API_VERSION,
            "invocation_id": "invocation-1",
            "command_id": "count-selection",
            "parameters": {},
            "context": {"values": {"selected_text": "one two"}},
        }

    def test_parse_versioned_request(self):
        self.assertEqual(parse_request(json.dumps(self.request))["command_id"], "count-selection")

    def test_v1_sdk_accepts_and_preserves_additive_request_fields(self):
        # API v1 may add optional envelope/context fields without requiring
        # every existing plugin to update in lockstep. Required fields and
        # the major version remain validated by parse_request.
        self.request["future_optional_field"] = {"schema_version": 2}
        self.request["context"]["future_context_field"] = ["opaque", "data"]
        parsed = parse_request(json.dumps(self.request))
        self.assertEqual(parsed["command_id"], "count-selection")
        self.assertEqual(parsed["context"]["values"]["selected_text"], "one two")
        self.assertEqual(parsed["future_optional_field"], {"schema_version": 2})
        self.assertEqual(parsed["context"]["future_context_field"], ["opaque", "data"])

    def test_rejects_unsupported_version_and_non_object_parameters(self):
        self.request["api_version"] = API_VERSION + 1
        with self.assertRaises(ProtocolError):
            parse_request(json.dumps(self.request))
        self.request["api_version"] = API_VERSION
        self.request["parameters"] = []
        with self.assertRaises(ProtocolError):
            parse_request(json.dumps(self.request))

    def test_response_is_versioned_and_rejects_actions_on_error(self):
        self.assertEqual(response(message="ok")["api_version"], API_VERSION)
        with self.assertRaises(ValueError):
            response(status="error", proposals=[{"type": "anything"}])

    def test_project_plotlines_requires_versioned_scoped_context(self):
        self.request["context"]["values"]["plotlines"] = {
            "schema_version": 1,
            "plotlines": [
                {"id": "plot-1", "name": "The Crown", "scene_count": 4},
            ],
        }
        self.assertEqual(
            project_plotlines(self.request),
            [{"id": "plot-1", "name": "The Crown", "scene_count": 4}],
        )
        del self.request["context"]["values"]["plotlines"]
        with self.assertRaises(ProtocolError):
            project_plotlines(self.request)

    def test_scoped_project_context_helpers_validate_without_widening_access(self):
        values = self.request["context"]["values"]
        values["characters"] = [
            {"id": "character-1", "full_name": "Mara Venn", "custom_metadata": []}
        ]
        values["relationships"] = [
            {
                "source_character_id": "character-1",
                "target_character_id": "character-2",
                "trust": -25,
            }
        ]
        values["scene"] = {
            "scene": {"id": "scene-1", "title": "Arrival"},
            "actual_words": 42,
        }
        values["outline"] = {
            "schema_version": 1,
            "items": [
                {
                    "type": "scene",
                    "id": "scene-1",
                    "title": "Arrival",
                    "synopsis": "A guest reaches the station.",
                    "planned_words": 1200,
                    "actual_words": 0,
                    "parent": {"type": "structural", "id": "chapter-1"},
                    "position": 0,
                }
            ],
        }
        values["custom_metadata"] = [
            [{"id": "field-1", "name": "Faction", "value_type": "text"}, {"value": "Crown"}]
        ]

        self.assertEqual(project_characters(self.request)[0]["full_name"], "Mara Venn")
        self.assertEqual(project_relationships(self.request)[0]["trust"], -25)
        self.assertEqual(active_scene(self.request)["scene"]["id"], "scene-1")
        outline_item = project_outline(self.request)[0]
        self.assertEqual(outline_item["id"], "scene-1")
        self.assertEqual(outline_item["synopsis"], "A guest reaches the station.")
        self.assertEqual(outline_item["actual_words"], 0)
        self.assertEqual(selected_custom_metadata(self.request)[0][1]["value"], "Crown")
        self.assertNotIn("buffer_id", self.request["context"])

    def test_scoped_project_context_helpers_reject_missing_or_malformed_grants(self):
        for reader in (
            project_characters,
            project_relationships,
            active_scene,
            project_outline,
            selected_custom_metadata,
        ):
            with self.subTest(reader=reader.__name__), self.assertRaises(ProtocolError):
                reader(self.request)

        self.request["context"]["values"]["characters"] = [{"id": "character-1"}]
        with self.assertRaises(ProtocolError):
            project_characters(self.request)
        self.request["context"]["values"]["relationships"] = [
            {"source_character_id": "same", "target_character_id": "same", "trust": 0}
        ]
        with self.assertRaises(ProtocolError):
            project_relationships(self.request)
        self.request["context"]["values"]["outline"] = {"schema_version": 2, "items": []}
        with self.assertRaises(ProtocolError):
            project_outline(self.request)
        self.request["context"]["values"]["plotlines"] = {
            "schema_version": 2,
            "plotlines": [],
        }
        with self.assertRaises(ProtocolError):
            project_plotlines(self.request)

    def test_project_outline_rejects_malformed_planning_fields(self):
        item = {
            "type": "structural",
            "kind": "chapter",
            "id": "chapter-1",
            "title": "Chapter One",
            "synopsis": None,
            "planned_words": 1200,
            "parent": {"type": "book", "id": "book-1"},
            "position": 0,
        }
        self.request["context"]["values"]["outline"] = {
            "schema_version": 1,
            "items": [item],
        }
        self.assertEqual(project_outline(self.request)[0]["kind"], "chapter")
        malformed_values = [
            {**item, "title": 4},
            {**item, "synopsis": []},
            {**item, "kind": "scene"},
            {**item, "planned_words": True},
            {**item, "position": -1},
        ]
        for malformed in malformed_values:
            with self.subTest(malformed=malformed), self.assertRaises(ProtocolError):
                self.request["context"]["values"]["outline"] = {
                    "schema_version": 1,
                    "items": [malformed],
                }
                project_outline(self.request)

    def test_ai_generate_builds_bounded_local_provider_proposal(self):
        proposal = ai_generate(
            model="author-model",
            instruction="Summarise for the author",
            source_text="Synthetic text",
        )
        self.assertEqual(proposal["type"], "ai_generate")
        self.assertEqual(proposal["source_text"], "Synthetic text")
        with self.assertRaises(ValueError):
            ai_generate(model="model", instruction="", source_text="text")
        with self.assertRaises(ValueError):
            ai_generate(model="model", instruction="prompt", source_text="x" * (192 * 1024 + 1))

    def test_outline_move_helper_builds_stable_selection_bound_proposal(self):
        proposal = move_outline_item(
            project_id="project-a",
            expected_project_revision="project-r4",
            selected_item_id="chapter:00000000-0000-0000-0000-000000000001",
            direction="later",
        )
        self.assertEqual(proposal["type"], "move_outline_selection")
        self.assertEqual(proposal["direction"], "later")
        self.assertEqual(proposal["expected_project_revision"], "project-r4")
        with self.assertRaises(ValueError):
            move_outline_item(
                project_id="project-a", expected_project_revision="r4",
                selected_item_id="book:00000000-0000-0000-0000-000000000001",
                direction="later",
            )
        with self.assertRaises(ValueError):
            move_outline_item(
                project_id="project-a", expected_project_revision="r4",
                selected_item_id="scene:not-a-uuid", direction="up",
            )

    def test_outline_duplicate_helper_requires_section_or_chapter_identity(self):
        proposal = duplicate_outline_subtree(
            project_id="project-a",
            expected_project_revision="r9",
            selected_item_id="chapter:00000000-0000-0000-0000-000000000001",
        )
        self.assertEqual(proposal["type"], "duplicate_outline_selection")
        self.assertEqual(proposal["item_id"], "chapter:00000000-0000-0000-0000-000000000001")
        with self.assertRaises(ValueError):
            duplicate_outline_subtree(
                project_id="project-a", expected_project_revision="r9",
                selected_item_id="scene:00000000-0000-0000-0000-000000000001",
            )
    def test_outline_conversion_helper_requires_different_structural_kind(self):
        proposal = convert_outline_subtree(
            project_id="project-a", expected_project_revision="r9",
            selected_item_id="chapter:00000000-0000-0000-0000-000000000001",
            target_kind="section",
        )
        self.assertEqual(proposal["type"], "convert_outline_selection")
        self.assertEqual(proposal["target_kind"], "section")
        for selected, target in (
            ("scene:00000000-0000-0000-0000-000000000001", "section"),
            ("chapter:00000000-0000-0000-0000-000000000001", "chapter"),
            ("section:00000000-0000-0000-0000-000000000001", "scene"),
            ("section:not-a-uuid", "chapter"),
        ):
            with self.assertRaises(ValueError):
                convert_outline_subtree(
                    project_id="project-a", expected_project_revision="r9",
                    selected_item_id=selected, target_kind=target,
                )
    def test_project_mutation_helpers_preserve_revision_bound_v1_shapes(self):
        insertion = insert_text(
            project_id="project-a",
            expected_project_revision="project-r3",
            buffer_id="buffer-a",
            expected_revision="doc-r8",
            byte_offset=4,
            text="new words",
        )
        self.assertEqual(insertion["type"], "insert_text")
        self.assertEqual(insertion["expected_revision"], "doc-r8")
        replacement = replace_text(
            project_id="project-a",
            expected_project_revision="project-r3",
            buffer_id="buffer-a",
            expected_revision="doc-r8",
            start_byte=4,
            end_byte=9,
            text="other",
        )
        self.assertEqual((replacement["start_byte"], replacement["end_byte"]), (4, 9))
        character = create_character(
            project_id="project-a",
            expected_project_revision="project-r3",
            name="Mara Venn",
            fields={"role": "major"},
        )
        self.assertEqual(character["fields"], {"role": "major"})
        update = update_character(
            project_id="project-a",
            expected_project_revision="project-r3",
            character_id="00000000-0000-0000-0000-000000000001",
            fields={"preferred_name": "Mara", "goal": "Find the ledger"},
        )
        self.assertEqual(update["type"], "update_character")
        self.assertEqual(update["fields"], {"preferred_name": "Mara", "goal": "Find the ledger"})
        self.assertEqual(update["expected_project_revision"], "project-r3")
        with self.assertRaises(ValueError):
            update_character(
                project_id="project-a", expected_project_revision="r3",
                character_id="character-a", fields={},
            )
        with self.assertRaises(ValueError):
            update_character(
                project_id="project-a", expected_project_revision="r3",
                character_id="character-a", fields={1: "invalid"},
            )
        metadata = set_custom_metadata(
            project_id="project-a",
            expected_project_revision="project-r3",
            owner_kind="character",
            owner_id="00000000-0000-0000-0000-000000000001",
            field_id="00000000-0000-0000-0000-000000000002",
            value={"Text": "Tower Guard"},
        )
        self.assertEqual(metadata["value"], {"Text": "Tower Guard"})
        self.assertEqual(metadata["owner_kind"], "character")
        cleared = set_custom_metadata(
            project_id="project-a", expected_project_revision="project-r3",
            owner_kind="scene", owner_id="scene-1", field_id="field-1", value=None,
        )
        self.assertIsNone(cleared["value"])
        with self.assertRaises(ValueError):
            set_custom_metadata(
                project_id="project-a", expected_project_revision="project-r3",
                owner_kind="workspace", owner_id="owner", field_id="field", value="x",
            )
        with self.assertRaises(ValueError):
            set_custom_metadata(
                project_id="project-a", expected_project_revision="project-r3",
                owner_kind="scene", owner_id="owner", field_id="field", value={"Text": float("nan")},
            )
        chapter = create_outline_item(
            project_id="project-a",
            expected_project_revision="project-r3",
            parent_id="book-a",
            kind="chapter",
            title="Chapter One",
            synopsis="A synthetic premise.",
        )
        wire = json.loads(json.dumps(response(proposals=[chapter])))
        self.assertEqual(wire["proposals"][0]["type"], "create_outline_item")
        outline_batch = create_outline_batch(
            project_id="project-a",
            expected_project_revision="project-r3",
            parent_id="section-a",
            kind="chapter",
            items=[{"title": "Chapter One"}, {"title": "Chapter Two", "synopsis": "Arrival."}],
        )
        self.assertEqual([item["title"] for item in outline_batch], ["Chapter One", "Chapter Two"])
        self.assertTrue(all(item["parent_id"] == "section-a" for item in outline_batch))
        self.assertTrue(all(item["kind"] == "chapter" for item in outline_batch))
        self.assertTrue(all(item["expected_project_revision"] == "project-r3" for item in outline_batch))
        with self.assertRaises(ValueError):
            create_outline_batch(
                project_id="project-a", expected_project_revision="r3", parent_id="section-a",
                kind="chapter", items=[],
            )
        with self.assertRaises(ValueError):
            create_outline_batch(
                project_id="project-a", expected_project_revision="r3", parent_id="section-a",
                kind="chapter", items=[{"title": "Chapter", "kind": "section"}],
            )
        mixed = create_outline_items(
            project_id="project-a",
            expected_project_revision="project-r3",
            parent_id="section-a",
            items=[
                {"kind": "section", "title": "Nested Part", "synopsis": "A nested arc."},
                {"kind": "chapter", "title": "Chapter Three"},
            ],
        )
        self.assertEqual([item["kind"] for item in mixed], ["section", "chapter"])
        self.assertTrue(all(item["parent_id"] == "section-a" for item in mixed))
        with self.assertRaises(ValueError):
            create_outline_items(
                project_id="project-a", expected_project_revision="r3", parent_id="section-a",
                items=[{"kind": "scene", "title": "Unsupported Scene"}],
            )

    def test_character_batch_helper_keeps_one_captured_project_revision(self):
        proposals = create_character_batch(
            project_id="project-a",
            expected_project_revision="project-r3",
            characters=[
                {"name": "Mara Venn", "fields": {"role": "major"}},
                {"name": "Ivo Sorn", "fields": {"role": "supporting"}},
            ],
        )
        self.assertEqual([proposal["name"] for proposal in proposals], ["Mara Venn", "Ivo Sorn"])
        self.assertTrue(all(proposal["project_id"] == "project-a" for proposal in proposals))
        self.assertTrue(all(proposal["expected_project_revision"] == "project-r3" for proposal in proposals))
        with self.assertRaises(ValueError):
            create_character_batch(
                project_id="project-a",
                expected_project_revision="project-r3",
                characters=[],
            )
        with self.assertRaises(ValueError):
            create_character_batch(
                project_id="project-a",
                expected_project_revision="project-r3",
                characters=[{"name": "Mara"}, "not a Character"],
            )

    def test_relationship_batch_helper_preserves_direction_and_one_revision(self):
        source = "00000000-0000-0000-0000-000000000001"
        first_target = "00000000-0000-0000-0000-000000000002"
        second_target = "00000000-0000-0000-0000-000000000003"
        proposals = set_character_relationship_batch(
            project_id="project-a",
            expected_project_revision="project-r4",
            relationships=[
                {"source_character_id": source, "target_character_id": first_target, "trust": 35},
                {"source_character_id": second_target, "target_character_id": source, "public_relationship": "rivals"},
            ],
        )
        self.assertEqual([item["source_character_id"] for item in proposals], [source, second_target])
        self.assertTrue(all(item["project_id"] == "project-a" for item in proposals))
        self.assertTrue(all(item["expected_project_revision"] == "project-r4" for item in proposals))
        with self.assertRaises(ValueError):
            set_character_relationship_batch(
                project_id="project-a", expected_project_revision="r4", relationships=[]
            )

        with self.assertRaises(ValueError):
            set_character_relationship_batch(
                project_id="project-a",
                expected_project_revision="r4",
                relationships=[{"source_character_id": source, "target_character_id": source}],
            )

    def test_scene_association_helper_is_revision_bound_and_rejects_duplicates(self):
        first = "00000000-0000-0000-0000-000000000001"
        second = "00000000-0000-0000-0000-000000000002"
        proposal = associate_characters_with_scene(
            project_id="project-a",
            expected_project_revision="revision-5",
            scene_id="scene-a",
            character_ids=[first, second],
        )
        self.assertEqual(proposal["type"], "associate_characters")
        self.assertEqual(proposal["character_ids"], [first, second])
        self.assertEqual(proposal["expected_project_revision"], "revision-5")
        with self.assertRaises(ValueError):
            associate_characters_with_scene(
                project_id="project-a",
                expected_project_revision="revision-5",
                scene_id="scene-a",
                character_ids=[first, first],
            )

    def test_project_mutation_helpers_reject_invalid_targets_and_ranges(self):
        with self.assertRaises(ValueError):
            insert_text(
                project_id="project-a",
                expected_project_revision="r1",
                buffer_id="buffer-a",
                expected_revision="d1",
                byte_offset=-1,
                text="text",
            )
        with self.assertRaises(ValueError):
            replace_text(
                project_id="project-a",
                expected_project_revision="r1",
                buffer_id="buffer-a",
                expected_revision="d1",
                start_byte=5,
                end_byte=5,
                text="text",
            )
        with self.assertRaises(ValueError):
            create_outline_item(
                project_id="project-a",
                expected_project_revision="r1",
                parent_id="book-a",
                kind="scene",
                title="Unsupported here",
            )

    def test_serve_emits_one_protocol_line_and_keeps_diagnostics_on_stderr(self):
        stdin = io.StringIO(json.dumps(self.request) + "\n")
        stdout = io.StringIO()
        stderr = io.StringIO()
        code = serve(
            lambda request: {"message": "two words", "proposals": []},
            stdin=stdin,
            stdout=stdout,
            stderr=stderr,
        )
        self.assertEqual(code, 0)
        self.assertEqual(len(stdout.getvalue().splitlines()), 1)
        self.assertEqual(json.loads(stdout.getvalue())["message"], "two words")
        self.assertEqual(stderr.getvalue(), "")

    def test_non_json_response_becomes_protocol_error(self):
        stdout = io.StringIO()
        stderr = io.StringIO()
        code = serve(
            lambda _: {"proposals": [{"bad": object()}]},
            stdin=io.StringIO(json.dumps(self.request) + "\n"),
            stdout=stdout,
            stderr=stderr,
        )
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(stdout.getvalue())["status"], "error")
        self.assertIn("could not be encoded", stdout.getvalue())
        self.assertIn("TypeError", stderr.getvalue())

    def test_handler_failure_emits_error_response_not_traceback_on_stdout(self):
        stdout = io.StringIO()
        stderr = io.StringIO()
        code = serve(
            lambda _: (_ for _ in ()).throw(RuntimeError("synthetic failure")),
            stdin=io.StringIO(json.dumps(self.request) + "\n"),
            stdout=stdout,
            stderr=stderr,
        )
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(stdout.getvalue())["status"], "error")
        self.assertIn("synthetic failure", stderr.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())


if __name__ == "__main__":
    unittest.main()
