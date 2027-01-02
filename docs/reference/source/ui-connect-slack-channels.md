# channels in ui/internal/connect/slack.go

[Documentation](../README.md) · Source reference

channels goes through the channels until the function has seen enough.

## Signature

```
func channels(ctx context.Context, key string, each func(slackChannel) bool) error
```

## Source

```
func channels(ctx context.Context, key string, each func(slackChannel) bool) error {
	with := url.Values{"types": {"public_channel,private_channel"}, "exclude_archived": {"true"}, "limit": {"200"}}
	for range 20 {
		var got struct {
			Channels []slackChannel
			Meta     struct {
				Next string `json:"next_cursor"`
			} `json:"response_metadata"`
		}
		if err := slackCall(ctx, key, "conversations.list", with, &got); err != nil {
			return err
		}
		for _, c := range got.Channels {
			if each(c) {
				return nil
			}
		}
		if got.Meta.Next == "" {
			return nil
		}
		with.Set("cursor", got.Meta.Next)
	}
	return nil
}
```

## Called from

- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/slack.go, lines 66 to 89](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go#L66-L89)

## See also

- [ui/internal/connect/slack.go](../source/ui-connect-slack.md)
