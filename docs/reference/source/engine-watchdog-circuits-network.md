# engine/src/watchdog/circuits/network.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Privacy: the programs that see your questions, code and pictures may only talk to this computer. A connection to another one ends the program at once.  It looks at the open connections about once a second. That finds a program that stays in contact with a server, and can miss a connection of a few milliseconds.

## Functions

- [`local`](../source/engine-watchdog-circuits-network-local.md) 
- [`leaves`](../source/engine-watchdog-circuits-network-leaves.md) True when a program talks to another computer, or lets other computers call it.
- [`from_proc`](../source/engine-watchdog-circuits-network-from-proc.md) Reads `/proc/net/tcp` and `/proc/net/tcp6`, for the sockets of one program.
- [`from_lsof`](../source/engine-watchdog-circuits-network-from-lsof.md) Reads what `lsof -nP -iTCP -Fn` prints: `n127.0.0.1:80` or `n10.0.0.2:5-&gt;1.2.3.4:443`.
- [`c`](../source/engine-watchdog-circuits-network-c.md) 

[engine/src/watchdog/circuits/network.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs)
