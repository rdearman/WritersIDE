# WIDE Python Plugin SDK v1

`wide_plugin_api.py` is a zero-dependency helper for external Python plugin
executables using the WIDE versioned JSON-lines protocol. Copy or vendor the
file into an independently installed plugin; WIDE does not install Python
packages or plugin dependencies. A command process receives one request and
must write exactly one response JSON line to stdout. Diagnostics go to stderr.

```python
from wide_plugin_api import serve


def handle(request):
    selected = request["context"].get("values", {}).get("selected_text", "")
    return {"message": f"Selected passage: {len(selected.split())} words"}


if __name__ == "__main__":
    raise SystemExit(serve(handle))
```

The manifest remains the authority for command IDs, contexts, parameters and
permission requests. A plugin must not infer permission from data being
present, open a WIDE database, or write project files. To propose a mutation,
return only an action supported by the documented API and declared/granted
capabilities. Unsupported actions fail closed. A separate process is failure
isolation, not an operating-system sandbox.

Run the dependency-free contract tests from this directory:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s tests -v
```

See [`plugins/examples/selection-word-count`](../../examples/selection-word-count/README.md)
for a complete read-only manifest and executable, and the production host test
`documented_read_only_python_example_runs_through_the_host_contract` for its
granted selection read and response validation.
