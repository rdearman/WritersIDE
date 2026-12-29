from wide_plugin_api import convert_outline_subtree, serve


TARGETS = {
    "convert-to-section": "section",
    "convert-to-chapter": "chapter",
}


def handle(request):
    target_kind = TARGETS.get(request["command_id"])
    if target_kind is None:
        raise ValueError("unsupported outline conversion command")
    context = request["context"]
    return {
        "proposals": [
            convert_outline_subtree(
                project_id=context["project_id"],
                expected_project_revision=context["project_revision"],
                selected_item_id=context["values"]["outline_selected_item_id"],
                target_kind=target_kind,
            )
        ]
    }


if __name__ == "__main__":
    raise SystemExit(serve(handle))
