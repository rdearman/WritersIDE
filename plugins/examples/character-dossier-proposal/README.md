# Character dossier proposal example

This Python API v1 example shows how an external character-generation tool can
collect author input through WIDE's typed command parameter dialogue, then
return a stable-ID and project-revision-bound Character proposal. It does not
open WIDE's database or write project files. WIDE validates the dossier,
previews the proposed Character, applies an accepted proposal through the
existing application service, and exposes the normal Undo/Redo path.

The example starts with a name, optional goal and optional exact existing
plotline name so the workflow is usable without configuring a schema. It uses
the separately granted Character catalogue to reject a duplicate canonical
name and the plotline catalogue to map that name to WIDE's stable plotline ID;
the host still checks the ID and applies the proposal through the Character
service. A real standalone generator can replace the small
deterministic field mapping while keeping the same proposal boundary.
It does not change or import the separately maintained
`plugins/character-generator/` project.

## Try it in a disposable project

Copy this directory to the disposable project's
`.writers-ide/plugins/character-dossier-proposal/` directory. Copy
`plugins/sdk/python/wide_plugin_api.py` into that same directory as
`wide_plugin_api.py`. In WIDE, rescan in **Tools → Plugin Manager**, review the
manifest, review `character.create`, `character.read` and `plotline.read`, and
enable the plugin.
In the Characters workspace, choose **Plugins → Prepare Character Dossier**,
enter a name, optional goal and optional plotline name, then inspect the WIDE
preview. Escape leaves the project unchanged; Enter accepts it. Test ordinary
Edit → Undo/Redo afterwards.
WIDE does not install Python dependencies or remove plugin files/data.

Run the host contract test with:

```sh
cargo test --locked -p story-plugin-host documented_character_dossier_example_runs_through_host -- --exact
```
