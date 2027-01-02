# engine/src/plugin.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Plugins: a folder with a `plugin.json`. Three kinds:    audit   adds rules to /sightaud (a rules.json file, no code)   prompt  adds a command that asks the local model a prepared question   run     adds a command that starts a program from the plugin&#x27;s folder  Bundled plugins are built into the program. Others live in ~/.fenvyr/plugins and are only ever added by the user, from the terminal. A plugin inside a project folder is never loaded: opening someone&#x27;s code must not run it.

## Functions

- [`bundled_rules`](../source/engine-plugin-bundled-rules.md) 
- [`dir`](../source/engine-plugin-dir.md) 
- [`off_file`](../source/engine-plugin-off-file.md) 
- [`off`](../source/engine-plugin-off.md) 
- [`check`](../source/engine-plugin-check.md) 
- [`read`](../source/engine-plugin-read.md) Reads and checks one plugin folder.
- [`all`](../source/engine-plugin-all.md) 
- [`command`](../source/engine-plugin-command.md) 
- [`add`](../source/engine-plugin-add.md) Installs a copy, so later changes to the original do not take effect unseen.
- [`remove`](../source/engine-plugin-remove.md) 
- [`switch`](../source/engine-plugin-switch.md) 
- [`made`](../source/engine-plugin-made.md) 

[engine/src/plugin.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
