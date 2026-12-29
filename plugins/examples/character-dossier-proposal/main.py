"""Parameter-driven Character proposal example for WIDE API v1."""

from wide_plugin_api import (
    create_character,
    project_characters,
    project_plotlines,
    response,
    serve,
)


def handle(request):
    context = request["context"]
    parameters = request["parameters"]
    name = parameters["name"].strip()
    if not name:
        raise ValueError("Character name may not be blank")
    if any(
        character["full_name"].casefold() == name.casefold()
        for character in project_characters(request)
    ):
        raise ValueError("A Character with this canonical name already exists in WIDE")
    goal = parameters.get("goal", "").strip()
    requested_plotline = parameters.get("primary_plotline", "").strip()
    fields = {
        "preferred_name": name.split()[0],
        "role": "supporting",
    }
    if goal:
        fields["goals"] = goal
    if requested_plotline:
        matches = [
            plotline
            for plotline in project_plotlines(request)
            if plotline["name"].casefold() == requested_plotline.casefold()
        ]
        if len(matches) != 1:
            raise ValueError(
                "Primary plotline must match one existing WIDE plotline: "
                + ", ".join(plotline["name"] for plotline in project_plotlines(request))
            )
        fields["primary_plotline_id"] = matches[0]["id"]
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
