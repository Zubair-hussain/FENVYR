# Go Telemetry: Overview

Go telemetry uses three core data types:

- [_Counters_](#counters) are lightweight counts of named events, instrumented
  in the toolchain program. If collection is enabled (the [mode](#config)
  is **local** or **on**), counters are written to a memory-mapped file in the
  local file system.
- [_Reports_](#reports) are aggregated summaries of counters for a given week.
  If uploading is enabled (the [mode](#config) is **on**), reports for
  [approved counters](#proposals) are uploaded to [telemetry.go.dev], where
  they are publicly accessible.
- [_Charts_](#charts) summarize uploaded reports for all users.
  Charts can be viewed at [telemetry.go.dev].

All local Go telemetry data and configuration is stored in the directory
`[os.UserConfigDir()](/pkg/os#UserConfigDir)/go/telemetry`
directory. Below, we'll refer to this directory as ``.

The diagram below illustrates this data flow.

In the rest of this document, we'll explore the components of this diagram. But
first, let's learn more about the configuration that controls it.

---
Source: The Go project, https://go.dev/doc/telemetry. Licence: BSD 3-Clause, text CC BY 4.0.
