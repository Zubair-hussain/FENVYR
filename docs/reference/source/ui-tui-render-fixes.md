# fixes in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

fixes shows each repair as a step of its own, with the change below it.

## Signature

```
func (m *Model) fixes(raw json.RawMessage)
```

## Source

```
func (m *Model) fixes(raw json.RawMessage) {
	var r result
	if json.Unmarshal(raw, &r) != nil {
		return
	}
	for _, x := range r.Results {
		tried := make([]string, 0, len(x.Attempts))
		for _, a := range x.Attempts {
			if !a.OK {
				tried = append(tried, dim.Render(fmt.Sprintf("%s did not work: %s", a.Method, first(a.Reason, 1))))
			}
		}
		at := fmt.Sprintf("%s:%d", x.Target.File, x.Target.Line)
		if !x.Fixed {
			s := red.Render("Not fixed: ") + first(x.Target.Message, 1)
			if x.Note != "" {
				tried = append(tried, clean(x.Note))
			}
			m.did(false, "Fix", at, strings.Join(append([]string{s}, tried...), "\n"))
			continue
		}
		d, plus, minus := diff(x.Diff, max(min(m.w-8, 110), 10))
		s := fmt.Sprintf("Added %s, removed %s. Proved by %s", many(plus, "line"), many(minus, "line"), clean(x.VerifiedBy))
		m.did(true, "Update", at, dim.Render(first(x.Target.Message, 1))+"\n"+strings.Join(append(tried, s), "\n")+"\n"+d)
	}
	switch {
	case r.Message != "":
		m.say(clean(r.Message))
	case r.Total == 0:
		m.say("There are no errors to fix.")
	default:
		s := bold.Render(fmt.Sprintf("%d of %d fixed.", r.Fixed, r.Total))
		if r.Fixed > 0 {
			s += " Read the changes before you keep them. /undo takes back the newest one."
		}
		m.say(s)
	}
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/render.go, lines 204 to 241](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L204-L241)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
