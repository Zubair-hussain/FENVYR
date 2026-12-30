# Introduction: How To Use

To start, run your tests using the race detector (`go test -race`).
The race detector only finds races that happen at runtime, so it can't find
races in code paths that are not executed.
If your tests have incomplete coverage,
you may find more races by running a binary built with `-race` under a realistic
workload.

---
Source: The Go project, https://go.dev/doc/articles/race_detector. Licence: BSD 3-Clause, text CC BY 4.0.
