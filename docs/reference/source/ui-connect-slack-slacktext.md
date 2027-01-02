# slackText in ui/internal/connect/slack.go

[Documentation](../README.md) · Source reference

slackText turns Slack&#x27;s own marks for people, channels and links into Markdown.

## Signature

```
func slackText(t string, who func(string) string) string
```

## Source

```
func slackText(t string, who func(string) string) string {
	t = slackMark.ReplaceAllStringFunc(t, func(s string) string {
		to, shown, _ := strings.Cut(s[1:len(s)-1], "|")
		switch {
		case strings.HasPrefix(to, "@"):
			if shown == "" {
				shown = who(to[1:])
			}
			return "@" + label(shown)
		case strings.HasPrefix(to, "#"), strings.HasPrefix(to, "!"):
			if shown == "" {
				shown = to[1:]
			}
			return string("#@"[strings.Index("#!", to[:1])]) + label(strings.TrimLeft(shown, "@#"))
		case shown != "" && shown != to:
			return linked(shown, to)
		}
		return to
	})
	return html.UnescapeString(t)
}
```

## Called from

- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/slack.go, lines 221 to 241](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go#L221-L241)

## See also

- [ui/internal/connect/slack.go](../source/ui-connect-slack.md)
