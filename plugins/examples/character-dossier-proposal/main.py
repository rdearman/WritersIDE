"""Parameter-driven Character proposal example for WIDE API v1."""

from wide_plugin_api import create_character, response, serve


def handle(request):
    context = request["context"]
    parameters = request["parameters"]
    name = parameters["name"].strip()
    if not name:
        raise ValueError("Character name may not be blank")
    goal = parameters.get("goal", "").strip()
    fields = {
        "preferred_name": name.split()[0],
        "role": "supporting",
    }
    if goal:
        fields["goals"] = goal
    proposal = create_character(
        project_id=context["project_id"],
        expected_project_revision=context["project_revision"],
        name=name,
        fields=fields,
    )
    return response(
        message="Dossier prepared; WIDE will show it before any project change",
        proposals=[proposal],
    )


if __name__ == "__main__":
    raise SystemExit(serve(handle))
