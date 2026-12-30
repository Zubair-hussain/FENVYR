# Coverage profiling support for integration tests: Building a binary for coverage profiling

To build an application for collecting coverage profiles, pass the `-cover` flag when invoking `go build` on your application binary target. See the section [below](#packageselection) for a sample `go build -cover` invocation.
The resulting binary can then be run using an environment variable setting to capture coverage profiles (see the next section on [running](#running)).

---
Source: The Go project, https://go.dev/doc/build-cover. Licence: BSD 3-Clause, text CC BY 4.0.
