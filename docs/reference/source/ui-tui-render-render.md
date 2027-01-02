# render in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

render turns an engine result into text for the transcript.

## Signature

```
func render(method string, raw json.RawMessage, streamed bool) string
```

## Source

```
func render(method string, raw json.RawMessage, streamed bool) string {
	var r result
	if err := json.Unmarshal(raw, &r); err != nil {
		return red.Render("The engine sent something this version cannot read: " + err.Error())
	}
	var b strings.Builder
	p := func(f string, a ...any) { fmt.Fprintf(&b, f+"\n", a...) }
	switch method {
	case "index":
		p("%s %s, %s, %s in %.2fs", green.Render("Indexed"), plural(string(r.Files), "file"), plural(fmt.Sprint(r.Lines), "line"), plural(string(r.Symbols), "symbol"), r.Seconds)
		for i, l := range r.Languages {
			if i == 8 {
				break
			}
			p("    %-12v %.0f lines", l[0], l[1])
		}
	case "search", "find":
		for _, h := range r.Hits {
			p("%s  %s", h.place(), clean(h.Text))
		}
		if len(r.Hits) == 0 {
			p("Nothing found.")
		}
	case "symbol":
		var s []struct {
			place
			Name, Kind string
		}
		_ = json.Unmarshal(r.Symbols, &s)
		for _, h := range s {
			p("%s  %s %s", h.place, dim.Render(h.Kind), clean(h.Name))
		}
		if len(s) == 0 {
			p("Nothing found.")
		}
	case "errors":
		errs := 0
		for i, d := range r.Diagnostics {
			if d.Severity == "error" {
				errs++
			}
			if i >= 40 {
				continue
			}
			p("%s  %s: %s %s", d.place, severity(d.Severity), clean(d.Message), dim.Render(clean(d.Code)))
			if d.Text != "" {
				p("    %s", dim.Render(clean(d.Text)))
			}
			if d.Help != "" {
				p("    help: %s", first(d.Help, 2))
			}
		}
		if n := len(r.Diagnostics) - 40; n > 0 {
			p("... and %d more", n)
		}
		p("%s, %s", bold.Render(many(errs, "error")), many(len(r.Diagnostics)-errs, "warning"))
		for _, s := range r.Ran {
			p("    %s %s", green.Render("checked"), clean(s))
		}
		var skipped []string
// … 140 more lines
```

## Called from

- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/render.go, lines 244 to 443](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L244-L443)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
