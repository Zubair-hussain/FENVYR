# Plugins

[Documentation](../README.md) · How it works

`engine/src/plugin.rs` reads a `plugin.json` from `plugins/` and from `~/.fenvyr/plugins`. A plugin cannot take the name of a built-in command or read files outside its own folder. The app window can switch plugins on and off, but only the command line can add one.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
