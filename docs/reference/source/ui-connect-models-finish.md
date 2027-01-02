# finish in ui/internal/connect/models.go

[Documentation](../README.md) · Source reference

finish turns what a model said into a result, and remembers it for the next question.

## Signature

```
func finish(h *Hub, name, model, question, answer string, files []string, declined, cut bool) (result, error)
```

## Source

```
func finish(h *Hub, name, model, question, answer string, files []string, declined, cut bool) (result, error) {
	if declined {
		return result{}, errors.New(Find(name).Title + " declined to answer this. Ask it in another way")
	}
	if answer == "" {
		return result{}, errors.New(Find(name).Title + " sent an empty answer. Try again")
	}
	h.remember(name, question, answer)
	if cut {
		answer += "\n\nThe answer was cut off here because it reached the longest allowed length."
	}
	return result{Answer: answer, Sources: files, Usage: online(model)}, nil
}
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/connect/models.go, lines 114 to 126](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go#L114-L126)

## See also

- [ui/internal/connect/models.go](../source/ui-connect-models.md)
