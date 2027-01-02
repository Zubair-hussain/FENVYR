# Add a plugin

[Documentation](../README.md) · Tutorial

A plugin is a folder with a `plugin.json`. This one adds `/names`:

```
{
  "name": "names",
  "version": "1.0.0",
  "about": "Suggests clearer names for one file",
  "kind": "prompt",
  "command": "names",
  "args": "file",
  "system": "You suggest clearer names for variables and functions. At most five, each with a reason.",
  "prompt": "Suggest better names.\n\n{file}"
}
```

```
fenvyr plugin add C:\plugins\names
fenvyr plugin off names
fenvyr plugins
```

There are three kinds: `audit` (a list of rules, like sightaud), `prompt` (instructions for the model) and `run` (a program). Look at [`plugins`](https://github.com/Zubair-hussain/FENVYR/blob/main/plugins) for examples. A plugin of the kind `run` can do anything a program can, so add only the ones you trust.

`prompt` texts may hold `{text}` (what was typed), `{file}` (a source file with line numbers) or `{input}` (a text, or a file that holds it). `"model": "words"` uses the general model instead of the one for code. An `audit` plugin with `"alone": true` runs only with its own command, and not as part of `/sightaud`.

[Source of this page: docs/TUTORIAL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TUTORIAL.md)
