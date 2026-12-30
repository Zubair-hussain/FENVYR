# profiling.sampling --- Statistical profiler: Command-line interface

The complete command-line interface for reference.

### Global options

**`run`**

   Run and profile a Python script or module.

**`attach`**

   Attach to and profile a running process by PID.

**`dump`**

   Print a single one-shot snapshot of a running process's Python stack.

**`replay`**

   Convert a binary profile file to another output format.

### Dump options

The following options apply to the `dump` subcommand:

**`-a, --all-threads`**

   Dump all threads in the target process instead of just the main thread.

**`--native`**

   Include `<native>` frames for non-Python code.

**`--no-gc`**

   Exclude `<GC>` frames for active garbage collection.

**`--opcodes`**

   Show bytecode opcode names when available.

**`--async-aware`**

   Reconstruct the stack across `await` boundaries for asyncio
   applications.

**`--async-mode <mode>`**

   Async stack mode: `running` (only the running task) or `all`
   (all tasks including waiting). Defaults to `all` for `dump`.
   Requires `--async-aware`.

**`--blocking`**

   Pause all threads in the target process while reading the stack.

### Sampling options

**`-r <rate>, --sampling-rate <rate>`**

   Sampling rate (for example, `10000`, `10khz`, `10k`). Default: `1khz`.

**`-d <seconds>, --duration <seconds>`**

   Profiling duration in seconds. Default: run to completion.

**`-a, --all-threads`**

   Sample all threads, not just the main thread.

**`--realtime-stats`**

   Display sampling statistics during profiling.

**`--native`**

   Include `<native>` frames for non-Python code.

**`--no-gc`**

   Exclude `<GC>` frames for garbage collection.

**`--async-aware`**

   Enable async-aware profiling for asyncio programs.

**`--opcodes`**

   Gather bytecode opcode information for instruction-level profiling. Shows
   which bytecode instructions are executing, including specializations.
   Compatible with `--live`, `--flamegraph`, `--heatmap`, and `--gecko`
   formats only.

**`--subprocesses`**

   Also profile subprocesses. Each subprocess gets its own profiler
   instance and output file. Incompatible with `--live`.

**`--blocking`**

   Pause the target process during each sample. This ensures consistent
   stack traces at the cost of slowing down the target. Use with longer
   intervals (1000 µs or higher) to minimize impact. See `blocking-mode`
   for details.

### Mode options

**`--mode <mode>`**

   Sampling mode: `wall` (default), `cpu`, `gil`, or `exception`.
   The `cpu`, `gil`, and `exception` modes are incompatible with
   `--async-aware`.

**`--async-mode <mode>`**

   Async profiling mode: `running` (default) or `all`.
   Requires `--async-aware`.

### Output options

**`--pstats`**

   Generate pstats statistics. This is the default.
   When written to stdout, the output is a text table; with `-o`,
   it is a binary pstats file.

**`--collapsed`**

   Generate collapsed stack format for external flame graph tools.

**`--flamegraph`**

   Generate self-contained HTML flame graph.

**`--diff-flamegraph <baseline.bin>`**

   Generate differential flamegraph comparing to a baseline binary profile.

**`--gecko`**

   Generate Gecko JSON format for Firefox Profiler.

**`--heatmap`**

   Generate HTML heatmap with line-level sample counts.

**`--binary`**

   Generate high-performance binary format for later conversion with the
   `replay` command.

**`--compression <type>`**

   Compression for binary format: `auto` (use zstd if available, default),
   `zstd`, or `none`.

**`-o <path>, --output <path>`**

   Output file or directory path. Default behavior varies by format:
   binary pstats file. Other formats generate a file named
   `<format>_<PID>.<ext>` (for example, `flamegraph_12345.html`).

**`--browser`**

   Automatically open HTML output (`--flamegraph` and
   When profiling with `--subprocesses`, only the main process
   opens the browser; subprocess outputs are never auto-opened.

### pstats display options

These options apply only to pstats format output.

**`--sort <key>`**

   Sort order: `nsamples`, `tottime`, `cumtime`, `sample-pct`,
   `cumul-pct`, `nsamples-cumul`, or `name`. Default: `nsamples`.

**`-l <count>, --limit <count>`**

   Maximum number of entries to display. Default: 15.

**`--no-summary`**

   Omit the Legend and Summary of Interesting Functions sections from output.

### Run command options

**`-m, --module`**

   Treat the target as a module name rather than a script path.

**`--live`**

   Start interactive terminal interface instead of batch profiling.

**See also:**

   `profiling`
      Overview of Python profiling tools and guidance on choosing a profiler.

   `profiling.tracing`
      Deterministic tracing profiler for exact call counts and timing.

   `pstats`
      Statistics analysis for profile data.

   [Firefox Profiler](https://profiler.firefox.com)
      Web-based profiler that accepts Gecko format output. See the
      [documentation](https://profiler.firefox.com/docs/#/) for usage details.

   [FlameGraph](https://github.com/brendangregg/FlameGraph)
      Tools for generating flame graphs from collapsed stack format.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.sampling.html. Licence: PSF License 2, examples 0BSD.
