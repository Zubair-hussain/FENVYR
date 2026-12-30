# Go Telemetry: The telemetry proposal process

Changes to the upload configuration or set of charts on [telemetry.go.dev] must
go through the _telemetry proposal process_, which is intended to ensure
transparency around changes to the telemetry configuration.

Notably, there is actually no distinction between upload configuration and
chart configuration in this process. Upload configuration is itself expressed
in terms of the aggregations that we want to render on telemetry.go.dev, based
on the principle that we should only collect data that we want to _see_.

The proposal process is as follows:

1. The proposer creates a CL modifying [config.txt] of the [chartconfig]
   package to contain the desired new counter aggregations.
2. The proposer files a [proposal] to merge this CL.
3. Once discussion on the issue resolves, the proposal is approved or declined
   by a member of the Go team.
4. An automatic process regenerates the upload config to allow uploading of the
   counters required for the new chart. This process will also regularly add
   new versions of the relevant programs to the upload config as they are
   released.

In order to be approved, new charts can't carry sensitive user information,
and additionally must be both useful and feasible. In order to be useful,
charts must serve a specific purpose, with actionable outcomes. In order to be
feasible, it must be possible to reliably collect the requisite data, and the
resulting measurements must be statistically significant. To demonstrate
feasibility, the proposer may be asked to instrument the target program with
counters and collect them locally first.

The full set of such proposals is available at the
[proposal project](https://github.com/orgs/golang/projects/29) on GitHub.

---
Source: The Go project, https://go.dev/doc/telemetry. Licence: BSD 3-Clause, text CC BY 4.0.
