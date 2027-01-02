# engine/src/watchdog/mod.rs: source of Fenvyr

[Documentation](../README.md) · Source files

The watchdog. It keeps Fenvyr from harming the computer it runs on, and the privacy of the person who uses it.  It is a set of fixed rules and not a language model: a model would need the processor and the graphics card it has to protect, and could be talked out of a rule.  - `circuits` judges one thing each: processor, graphics card, heat, memory, disk,   battery, network and secrets. - `logs` keeps what was done, in numbers, without your text. - `limits` are yours to change within a safe range. There is no switch to turn it off. - `computer` reads and slows down Windows, Linux and macOS.

## Functions

- [`name`](../source/engine-watchdog-mod-name.md) 
- [`private`](../source/engine-watchdog-mod-private.md) 
- [`works`](../source/engine-watchdog-mod-works.md) 
- [`stopped`](../source/engine-watchdog-mod-stopped.md) Why the watchdog ended this program, if it did.
- [`rested`](../source/engine-watchdog-mod-rested.md) Breaks do not count towards a time limit.
- [`work`](../source/engine-watchdog-mod-work.md) A model stays loaded between questions. It is only slowed while it works.
- [`begin`](../source/engine-watchdog-mod-begin.md) 
- [`drop`](../source/engine-watchdog-mod-drop.md) 
- [`lock`](../source/engine-watchdog-mod-lock.md) A bug elsewhere must not end the protection, so a poisoned lock is still used.
- [`limits`](../source/engine-watchdog-mod-limits.md) 
- [`start`](../source/engine-watchdog-mod-start.md) Limits this program, and begins to watch. Called once, before any work.
- [`watch_from_now_on`](../source/engine-watchdog-mod-watch-from-now-on.md) 
- [`guard`](../source/engine-watchdog-mod-guard.md) Puts a program under watch. `own_group` says that it may have started others.
- [`hide_secrets`](../source/engine-watchdog-mod-hide-secrets.md) Hides passwords and keys from a program before it starts.
- [`sent`](../source/engine-watchdog-mod-sent.md) A question leaves this computer. It is written down every time, without its text.
- [`before`](../source/engine-watchdog-mod-before.md) Before heavy work: refuses it when it would do harm, and waits while the computer is hot.
- [`refuse`](../source/engine-watchdog-mod-refuse.md) 
- [`read_graphics`](../source/engine-watchdog-mod-read-graphics.md) Asks the graphics card on its own thread, because an answer takes a tenth of a second.
- [`watch`](../source/engine-watchdog-mod-watch.md) 
- [`note`](../source/engine-watchdog-mod-note.md) 
- [`stop`](../source/engine-watchdog-mod-stop.md) 
- [`command`](../source/engine-watchdog-mod-command.md) `watchdog`, `watchdog cpu 60` and `watchdog reset`.
- [`sleeper`](../source/engine-watchdog-mod-sleeper.md) 

[engine/src/watchdog/mod.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)
