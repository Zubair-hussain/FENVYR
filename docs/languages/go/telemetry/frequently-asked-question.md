# Go Telemetry: Frequently Asked Question

**Q: How do I enable or disable Go telemetry?**

A: Use the `gotelemetry` command, which can be installed with `go install
golang.org/x/telemetry/cmd/gotelemetry@latest`. Run `gotelemetry off` to
disable everything, even local collection. Run `gotelemetry on` to enable
everything, including uploading approved counters to [telemetry.go.dev]. See
the [Configuration](#config) section for more info.

**Q: Where does local data get stored?**

A: In the `[os.UserConfigDir()](/pkg/os#UserConfigDir)/go/telemetry` directory.

**Q: How often does data get uploaded, if I opt in?**

A: Approximately once a week.

**Q: What data gets uploaded, if I opt in?**

A: Only counters that are listed in the
[upload config](https://telemetry.go.dev/config) may be uploaded.
This is generated from the [chart config], which may be more readable.

**Q: How do counters get added to the upload config?**

A: Through the [public proposal process](#proposals).

**Q: Where can I see telemetry data that has been uploaded?**

A: Uploaded data is available as charts or merged summaries at [telemetry.go.dev].

**Q: Where is the source code for Go telemetry?**

A: At [golang.org/x/telemetry](/pkg/golang.org/x/telemetry).

[`gopls`]: /pkg/golang.org/x/tools/gopls
[`govulncheck`]: /pkg/golang.org/x/vuln/cmd/govulncheck
[Delve]: /pkg/github.com/go-delve/delve#section-readme
[debug.BuildInfo]: /pkg/runtime/debug#BuildInfo
[proposal]: /issue/new?assignees=&labels=Telemetry-Proposal&projects=golang%2F29&template=12-telemetry.yml&title=x%2Ftelemetry%2Fconfig%3A+proposal+title
[telemetry.go.dev]: https://telemetry.go.dev
[chartconfig]: /pkg/golang.org/x/telemetry/internal/chartconfig
[config.txt]: https://go.googlesource.com/telemetry/+/refs/heads/master/internal/chartconfig/config.txt

---
Source: The Go project, https://go.dev/doc/telemetry. Licence: BSD 3-Clause, text CC BY 4.0.
