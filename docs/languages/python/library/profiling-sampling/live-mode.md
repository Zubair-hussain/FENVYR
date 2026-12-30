# profiling.sampling --- Statistical profiler: Live mode

Live mode (`--live`) provides a terminal-based real-time view of profiling
data, similar to the `top` command for system processes:

```python
python -m profiling.sampling run --live script.py
python -m profiling.sampling attach --live 12345
```

   Live mode displays real-time profiling statistics, showing combined
   data from multiple threads in a multi-threaded application.

The display updates continuously as new samples arrive, showing the current
hottest functions. This mode requires the `curses` module, which is
available on Unix-like systems but not on Windows. The terminal must be at
least 60 columns wide and 12 lines tall; larger terminals display more columns.

The header displays the top 3 hottest functions, sampling efficiency metrics,
and thread status statistics (GIL held percentage, CPU usage, GC time). The
main table shows function statistics with the currently sorted column indicated
by an arrow (▼).

When `--opcodes` is enabled, an additional opcode panel appears below the
main table, showing instruction-level statistics for the currently selected
function. This panel displays which bytecode instructions are executing most
frequently, including specialized variants and their base opcodes.

   Live mode with `--opcodes` enabled shows an opcode panel with a bytecode
   instruction breakdown for the selected function.

### Keyboard commands

Within live mode, keyboard commands control the display:

`q`
   Quit the profiler and return to the shell.

`s` / `S`
   Cycle through sort orders forward/backward (sample count, percentage,
   total time, cumulative percentage, cumulative time).

`p`
   Pause or resume display updates. Sampling continues in the background
   while the display is paused, so you can freeze the view to examine results
   without stopping data collection.

`r`
   Reset all statistics and start fresh. This is disabled after profiling
   finishes to prevent accidental data loss.

`/`
   Enter filter mode to search for functions by name. The filter uses
   case-insensitive substring matching against the filename and function name.
   Type a pattern and press Enter to apply, or Escape to cancel. Glob patterns
   and regular expressions are not supported.

`c`
   Clear the current filter and show all functions again.

`t`
   Toggle between viewing all threads combined or per-thread statistics.
   In per-thread mode, a thread counter (for example, `1/4`) appears showing
   your position among the available threads.

`←` `→` or `↑` `↓`
   In per-thread view, navigate between threads. Navigation wraps around
   from the last thread to the first and vice versa.

`+` / `-`
   Increase or decrease the display refresh rate. The range is 0.05 seconds
   (20 Hz, very responsive) to 1.0 second (1 Hz, lower overhead). Faster refresh
   rates use more CPU. The default is 0.1 seconds (10 Hz).

`x`
   Toggle trend indicators that show whether functions are becoming hotter
   or cooler over time. When enabled, increasing metrics appear in green and
   decreasing metrics appear in red, comparing each update to the previous one.

`h` or `?`
   Show the help screen with all available commands.

`j` / `k` (or `Up` / `Down`)
   Navigate through opcode entries in the opcode panel (when `--opcodes` is
   enabled). These keys scroll through the instruction-level statistics for the
   currently selected function.

When profiling finishes (duration expires or target process exits), the display
shows a "PROFILING COMPLETE" banner and freezes the final results. You can
still navigate, sort, and filter the results before pressing `q` to exit.

Live mode is incompatible with output format options (`--collapsed`,
interface rather than producing file output.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.sampling.html. Licence: PSF License 2, examples 0BSD.
