# Go Telemetry: Charts

In addition to accepting uploads, the [telemetry.go.dev] website makes uploaded
data publicly available. Each day, uploaded reports are processed into two
outputs, which are available on the [telemetry.go.dev] homepage.

- _merged_ reports merged counters from all uploads received on the given day.
- _charts_ plot uploaded data as specified in the [chart config], which was
  produced as part of the proposal process. Recall from the discussion of
  [counters](#counters) that counter names such as `foo:bar` are decomposed
  into the chart name `foo` and bucket name `bar`. Each chart aggregates
  counters with the same chart name into the corresponding buckets.

Charts are specified in the format of the [chartconfig] package. For example,
here's the chart config for the `gopls/client` chart.

    title: Editor Distribution
    counter: gopls/client:{vscode,vscodium,vscode-insiders,code-server,eglot,govim,neovim,coc.nvim,sublimetext,other}
    description: measure editor distribution for gopls users.
    type: partition
    issue: https://go.dev/issue/61038
    issue: https://go.dev/issue/62214 # add vscode-insiders
    program: golang.org/x/tools/gopls
    version: v0.13.0 # temporarily back-version to demonstrate config generation.

This configuration describes the chart to be produced, enumerates the set of
counters to be aggregated, and specifies the program versions to which the
chart applies. Additionally, the [proposal process](#proposals) requires that
an accepted proposal be associated with the chart. Here's the chart resulting
from that config:

---
Source: The Go project, https://go.dev/doc/telemetry. Licence: BSD 3-Clause, text CC BY 4.0.
