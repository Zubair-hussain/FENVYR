# Introduction: Options

The `GORACE` environment variable sets race detector options.
The format is:

```go
GORACE="option1=val1 option2=val2"
```

The options are:

- `log_path` (default `stderr`): The race detector writes
its report to a file named `log_path.pid`.
The special names `stdout`
and `stderr` cause reports to be written to standard output and
standard error, respectively.

- `exitcode` (default `66`): The exit status to use when
exiting after a detected race.

- `strip_path_prefix` (default `""`): Strip this prefix
from all reported file paths, to make reports more concise.

- `history_size` (default `1`): The per-goroutine memory
access history is `32K * 2**history_size elements`.
Increasing this value can avoid a "failed to restore the stack" error in reports, at the
cost of increased memory usage.

- `halt_on_error` (default `0`): Controls whether the program
exits after reporting first data race.

- `atexit_sleep_ms` (default `1000`): Amount of milliseconds
to sleep in the main goroutine before exiting.

Example:

```go
$ GORACE="log_path=/tmp/race/report strip_path_prefix=/my/go/sources/" go test -race
```

---
Source: The Go project, https://go.dev/doc/articles/race_detector. Licence: BSD 3-Clause, text CC BY 4.0.
