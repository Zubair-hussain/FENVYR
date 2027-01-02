# engine/src/watchdog/computer.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Everything that differs between Windows, Linux and macOS: reading how busy and how hot the computer is, and slowing down or ending a program.

## Functions

- [`ask`](../source/engine-watchdog-computer-ask.md) Runs a small tool of the system and returns what it prints.
- [`graphics`](../source/engine-watchdog-computer-graphics.md) Load and temperature of the busiest graphics card. NVIDIA&#x27;s tool is asked again each time: some drivers answer only…
- [`nvidia`](../source/engine-watchdog-computer-nvidia.md) 
- [`rest_of`](../source/engine-watchdog-computer-rest-of.md) Everything that can be read at once, without the processor and the graphics card.
- [`new`](../source/engine-watchdog-computer-new.md) 
- [`read`](../source/engine-watchdog-computer-read.md) 
- [`NtSuspendProcess`](../source/engine-watchdog-computer-ntsuspendprocess.md) 
- [`NtResumeProcess`](../source/engine-watchdog-computer-ntresumeprocess.md) 
- [`new`](../source/engine-watchdog-computer-new-2.md) 
- [`pause`](../source/engine-watchdog-computer-pause.md) 
- [`resume`](../source/engine-watchdog-computer-resume.md) 
- [`end`](../source/engine-watchdog-computer-end.md) 
- [`connections`](../source/engine-watchdog-computer-connections.md) 
- [`table`](../source/engine-watchdog-computer-table.md) All TCP connections of one kind: 2 is IPv4 and 23 is IPv6.
- [`behave`](../source/engine-watchdog-computer-behave.md) 
- [`limit_processor`](../source/engine-watchdog-computer-limit-processor.md) 
- [`times`](../source/engine-watchdog-computer-times.md) 
- [`memory_free`](../source/engine-watchdog-computer-memory-free.md) 
- [`disk_free_mb`](../source/engine-watchdog-computer-disk-free-mb.md) 
- [`battery`](../source/engine-watchdog-computer-battery.md) 
- [`processor_heat`](../source/engine-watchdog-computer-processor-heat.md) Windows tells the temperature of the processor only to administrators.
- [`other_graphics`](../source/engine-watchdog-computer-other-graphics.md) 
- [`new`](../source/engine-watchdog-computer-new-3.md) 
- [`send`](../source/engine-watchdog-computer-send.md) 
- [`pause`](../source/engine-watchdog-computer-pause-2.md) 
- [`resume`](../source/engine-watchdog-computer-resume-2.md) 
- [`end`](../source/engine-watchdog-computer-end-2.md) 
- [`connections`](../source/engine-watchdog-computer-connections-2.md) 
- [`connections`](../source/engine-watchdog-computer-connections-3.md) 
- [`cores`](../source/engine-watchdog-computer-cores.md) 
- [`behave`](../source/engine-watchdog-computer-behave-2.md) Fewer processor cores for Fenvyr and for everything it starts.
- [`keep_to`](../source/engine-watchdog-computer-keep-to.md) 
- [`keep_to`](../source/engine-watchdog-computer-keep-to-2.md) macOS cannot tie a program to cores. It gets fewer threads, and breaks.
- [`limit_processor`](../source/engine-watchdog-computer-limit-processor-2.md) 
- [`times`](../source/engine-watchdog-computer-times-2.md) 
- [`times`](../source/engine-watchdog-computer-times-3.md) 
- [`mach_host_self`](../source/engine-watchdog-computer-mach-host-self.md) 
- [`host_statistics`](../source/engine-watchdog-computer-host-statistics.md) 
- [`disk_free_mb`](../source/engine-watchdog-computer-disk-free-mb-2.md) 
- [`number`](../source/engine-watchdog-computer-number.md) 
- [`inside`](../source/engine-watchdog-computer-inside.md) 
- [`memory_free`](../source/engine-watchdog-computer-memory-free-2.md) 
- [`battery`](../source/engine-watchdog-computer-battery-2.md) 
- [`processor_heat`](../source/engine-watchdog-computer-processor-heat-2.md) 
- [`other_graphics`](../source/engine-watchdog-computer-other-graphics-2.md) Cards of AMD and some others, as Linux shows them.
- [`memory_free`](../source/engine-watchdog-computer-memory-free-3.md) 
- [`battery`](../source/engine-watchdog-computer-battery-3.md) 
- [`processor_heat`](../source/engine-watchdog-computer-processor-heat-3.md) 
- [`other_graphics`](../source/engine-watchdog-computer-other-graphics-3.md) 
- [`percent_after`](../source/engine-watchdog-computer-percent-after.md) The number that follows `key`.
- [`mac_battery`](../source/engine-watchdog-computer-mac-battery.md) 

[engine/src/watchdog/computer.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
