# Go Telemetry: Configuration

The behavior of Go telemetry is controlled by a single value: the telemetry
_mode_. The possible values for `mode` are `local` (the default), `on`, or
`off`:

- When `mode` is `local`, telemetry data is collected and stored on the local
  computer, but never uploaded to remote servers.
- When `mode` is `on`, data is collected, and may be uploaded depending on
  [sampling](#uploads).
- When `mode` is `off`, data is neither collected nor uploaded.

With Go 1.23 or later, the following commands interact with the telemetry mode:

- `go telemetry`: see the current mode.
- `go telemetry on`: set the mode to `on`.
- `go telemetry off`: set the mode to `off`.
- `go telemetry local`: set the mode to `local`.

Information about telemetry configuration is also available via read-only Go
environment variables:

- `go env GOTELEMETRY` reports the telemetry mode.
- `go env GOTELEMETRYDIR` reports the directory holding telemetry configuration
  and data.

The [`gotelemetry`](/pkg/golang.org/x/telemetry/cmd/gotelemetry) command can
also be used to configure the telemetry mode, as well as to inspect local
telemetry data. Use this command to install it:

```
go install golang.org/x/telemetry/cmd/gotelemetry@latest
```

For the complete usage information of the `gotelemetry` command line tool,
see its [package documentation](/pkg/golang.org/x/telemetry/cmd/gotelemetry).

---
Source: The Go project, https://go.dev/doc/telemetry. Licence: BSD 3-Clause, text CC BY 4.0.
