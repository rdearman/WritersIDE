# WIDE Python Plugin SDK v1

`wide_plugin_api.py` is a zero-dependency helper for external Python plugin
executables using the WIDE versioned JSON-lines protocol. Copy or vendor the
file into an independently installed plugin; WIDE does not install Python
packages or plugin dependencies. A command process receives one request and
must write exactly one response JSON line to stdout. Diagnostics go to stderr.

```python
from wide_plugin_api import create_outline_item, response, serve


def handle(request):
    context = request["context"]
    values = context.get("values", {})
    proposal = create_outline_item(
        project_id=context["project_id"],
        expected_project_revision=context["project_revision"],
        parent_id=values["outline_parent_id"],
        kind="chapter",
        title="Imported Chapter",
        synopsis="A proposed item; WIDE previews and validates it.",
    )
    return response(message="One chapter is ready for WIDE review", proposals=[proposal])


if __name__ == "__main__":
    raise SystemExit(serve(handle))
```

The command manifest must declare the corresponding capability, for example:

```toml
[[commands]]
id = "import-outline"
label = "Import Outline"
contexts = ["outline"]
requires = ["outline.create"]

[[permissions]]
capability = "outline.create"
scope = "selected_outline_parent"
reason = "Create the author's reviewed Section or Chapter outline items"
```

The manifest remains the authority for command IDs, contexts, parameters and
permission requests. A plugin must not infer permission from data being
present, open a WIDE database, or write project files. To read granted
context, use `project_characters`, `project_relationships`, `active_scene`,
`project_outline`, `project_plotlines` and `selected_custom_metadata`; each
raises `ProtocolError` if its separately granted context is absent or has an
unsupported shape. These helpers parse supplied data only; they cannot grant
access. To propose a mutation, use the helpers `insert_text`, `replace_text`, `create_character`,
`create_character_batch`, `associate_characters_with_scene`,
`set_character_relationship_batch`, `create_outline_item` and
`duplicate_outline_subtree`, `convert_outline_subtree`, or return the documented JSON proposal shape
directly. Character batches contain 1–100 dossiers sharing
one captured project revision; WIDE previews and applies the full group
atomically. Relationship batches contain up to 100 unique directed edges at
one captured revision; WIDE previews each edge and applies or undoes the group
atomically without creating reciprocal edges implicitly.
For ordered sibling creation, `create_outline_batch(...)` builds one
homogeneous Section/Chapter group, while `create_outline_items(...)` accepts an
explicit `kind` on each item to build one mixed Section/Chapter group beneath
the captured parent. WIDE checks each kind against the selected parent's
hierarchy rules and persists the sequence as one undoable transaction.
`move_outline_item(...)` proposes moving the exact Section, Chapter or Scene
captured in the Outline context one position earlier or later. WIDE previews
and rechecks the selected identity and project revision before using its
cross-parent movement service; the result uses the existing Undo/Redo history.
`duplicate_outline_subtree(...)` proposes copying the exact selected Section
or Chapter, including its descendants. WIDE requires a separate
`outline.duplicate/selected_outline_item` grant and presents the operation for
author confirmation before using its existing recursive copy and grouped
Undo/Redo services; Scene targets are rejected.
`convert_outline_subtree(...)` proposes a Section-to-Chapter or
Chapter-to-Section subtree conversion for the exact selected item. WIDE
previews it and calls the validated application service with guarded
Undo/Redo; Scene and same-kind targets are rejected.
Scene association batches contain 1–100 unique Character IDs for the captured
active Scene and are applied or undone together.
These helpers preserve captured project/buffer revision fields and reject
basic shape errors; WIDE remains authoritative for permission, target,
transaction and Undo/Redo validation. Unsupported actions fail closed. A
separate process is failure isolation, not an operating-system sandbox.

Run the dependency-free contract tests from this directory:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s tests -v
```

See [`plugins/examples/selection-word-count`](../../examples/selection-word-count/README.md)
for a complete manifest and executable, and the host test
`documented_python_example_runs_read_and_validated_edit_through_host` for its
granted selection read and revision-bound replacement proposal.

See [`plugins/examples/character-dossier-proposal`](../../examples/character-dossier-proposal/README.md)
for a typed-parameter Character workflow, including a WIDE-previewed,
project-revision-bound `create_character` proposal. It uses the scoped
Character and plotline readers to avoid a duplicate canonical name and resolve
the optional primary plotline. The host test
`documented_character_dossier_example_runs_through_host` installs the sample
into a temporary plugin root and verifies its real executable response.
