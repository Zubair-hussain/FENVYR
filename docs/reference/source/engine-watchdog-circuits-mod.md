# engine/src/watchdog/circuits/mod.rs: source of Fenvyr

[Documentation](../README.md) · Source files

The circuit breakers. Each one looks at one thing and says what to do about it. They only judge: reading the computer and acting on the answer happen outside, so every rule can be tested without heating up a real computer.

## Functions

- [`new`](../source/engine-watchdog-circuits-mod-new.md) 
- [`open`](../source/engine-watchdog-circuits-mod-open.md) 
- [`all`](../source/engine-watchdog-circuits-mod-all.md) Every circuit that depends on a measurement, for `fenvyr watchdog`.
- [`not_measured`](../source/engine-watchdog-circuits-mod-not-measured.md) 

[engine/src/watchdog/circuits/mod.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs)
