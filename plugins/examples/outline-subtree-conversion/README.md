# Outline subtree conversion example

This external Python API v1 plugin demonstrates a stable, service-mediated
structural proposal. Its two commands convert the exact selected Section to a
Chapter or Chapter to a Section, including the existing WIDE subtree conversion
rules. It does not open SQLite or write project files.

WIDE captures the selected item identity and project revision, checks the
separately granted `outline.convert/selected_outline_item` capability, shows a
confirmation preview and applies an accepted proposal through its existing
validated conversion service. Invalid types, a changed selection or stale
project revision are rejected. Accepted conversions use WIDE's structural
Undo/Redo history.

## Try in a disposable project

Copy this directory into the project's `.writers-ide/plugins/` directory, and
copy `plugins/sdk/python/wide_plugin_api.py` alongside `main.py`. In WIDE,
rescan in **Tools → Plugin Manager**, review the manifest and grant, then enable
the plugin. Select a Section or Chapter in the Outline and choose the matching
command from **Plugins**. Review the preview, accept or cancel, then verify the
result and use ordinary Undo/Redo. Scene selections are unsupported. WIDE
retains responsibility for validation, mutation and project persistence.

The plugin uses only Python's standard library and the vendored WIDE SDK. It
contains no manuscript fixture or author data.
