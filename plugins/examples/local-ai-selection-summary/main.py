"""Ask WIDE to broker a local-only AI summary of the selected passage."""

from wide_plugin_api import ai_generate, serve


def handle(request):
    context = request["context"]
    selected = context.get("values", {}).get("selected_text")
    if not isinstance(selected, str) or not selected.strip():
        raise ValueError("select a non-empty passage first")
    return {
        "message": "WIDE will show the source and ask before contacting its local provider",
        "proposals": [
            ai_generate(
                model="local-default",
                instruction=(
                    "Summarise this passage for the author in concise, neutral language. "
                    "Do not add facts that are not present in the passage."
                ),
                source_text=selected,
            )
        ],
    }


if __name__ == "__main__":
    raise SystemExit(serve(handle))
