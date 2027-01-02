# engine/src/watchdog/circuits/gpu.rs: source of Fenvyr

[Documentation](../README.md) · Source files

The graphics card. No system lets a program ask for &quot;at most 80%&quot; of it, so the model gets short breaks. Without a measurement the breaks have a fixed length.

## Functions

- [`judge`](../source/engine-watchdog-circuits-gpu-judge.md) 
- [`new`](../source/engine-watchdog-circuits-gpu-new.md) For the graphics card. A model that writes uses all of it, so the usual break comes at once: a card at full speed for…
- [`only_when_needed`](../source/engine-watchdog-circuits-gpu-only-when-needed.md) For a processor whose cores are limited already: no break until one is needed.
- [`measured`](../source/engine-watchdog-circuits-gpu-measured.md) One new measurement. Single ones jump between nothing and everything, because they fall into a break or not. So their…
- [`rest`](../source/engine-watchdog-circuits-gpu-rest.md) Above the heat limit half of the time is a break, and more with every degree.

[engine/src/watchdog/circuits/gpu.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
