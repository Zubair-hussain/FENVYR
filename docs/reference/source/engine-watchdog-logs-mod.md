# engine/src/watchdog/logs/mod.rs: source of Fenvyr

[Documentation](../README.md) · Source files

What the watchdog did, in `~/.fenvyr/logs/watchdog.log`, one JSON object a line.  An entry can only hold numbers and words written in this program. A question, a piece of code or the name of a file does not fit into one, so none can be written by mistake. The log stays on this computer and never grows above 1 MB.

## Functions

- [`folder`](../source/engine-watchdog-logs-mod-folder.md) 
- [`file`](../source/engine-watchdog-logs-mod-file.md) 
- [`write`](../source/engine-watchdog-logs-mod-write.md) A log that cannot be written must not stop the work. Tests leave your log alone.
- [`write_to`](../source/engine-watchdog-logs-mod-write-to.md) 
- [`recent`](../source/engine-watchdog-logs-mod-recent.md) The newest entries, newest first.
- [`date`](../source/engine-watchdog-logs-mod-date.md) Seconds since 1970 as `2027-01-01T12:30:00Z`.

[engine/src/watchdog/logs/mod.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/logs/mod.rs)
