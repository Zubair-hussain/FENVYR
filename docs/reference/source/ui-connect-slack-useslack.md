# useSlack in ui/internal/connect/slack.go

[Documentation](../README.md) · Source reference

## Signature

```
func useSlack(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
func useSlack(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	key := keys(slack)["key"]
	if text == "" {
		emit("progress", "asking Slack")
		var mine []slackChannel
		if err := channels(ctx, key, func(c slackChannel) bool {
			if c.Member {
				mine = append(mine, c)
			}
			return false
		}); err != nil {
			return result{}, err
		}
		slices.SortFunc(mine, func(a, b slackChannel) int { return strings.Compare(a.Name, b.Name) })
		var b strings.Builder
		b.WriteString("### Your channels\n\n")
		for _, c := range mine {
			fmt.Fprintf(&b, "- #%s", label(c.Name))
			if c.Private {
				b.WriteString(", private")
			}
			if c.Topic.Value != "" {
				b.WriteString(": " + label(html.UnescapeString(c.Topic.Value)))
			}
			b.WriteString("\n")
		}
		if len(mine) == 0 {
			b.WriteString("You are in no channel.\n")
		}
		b.WriteString("\nTo read the latest messages of one, use: `/slack #name`")
		return result{Answer: b.String()}, nil
	}
	id, name := "", ""
	if m := slackLink.FindStringSubmatch(text); m != nil {
		id = m[1]
	} else {
		name = strings.ToLower(strings.TrimPrefix(text, "#"))
		if name == "" || strings.ContainsAny(name, " /") {
			return result{}, errors.New("name one channel, such as: /slack #general")
		}
		emit("progress", "looking for #"+name)
		if err := channels(ctx, key, func(c slackChannel) bool {
			if c.Name == name {
				id = c.ID
			}
			return id != ""
		}); err != nil {
			return result{}, err
		}
		if id == "" {
			return result{}, fmt.Errorf("there is no channel #%s that you can see", name)
		}
	}
	emit("progress", "reading the latest messages")
	var got struct {
		Messages []struct {
			Text, User, Username, Subtype, TS string
			Replies                           int `json:"reply_count"`
		}
	}
// … 62 more lines
```

[ui/internal/connect/slack.go, lines 97 to 218](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go#L97-L218)

## See also

- [ui/internal/connect/slack.go](../source/ui-connect-slack.md)
