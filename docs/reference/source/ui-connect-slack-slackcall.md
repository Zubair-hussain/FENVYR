# slackCall in ui/internal/connect/slack.go

[Documentation](../README.md) · Source reference

slackCall asks Slack, which reports most errors inside a good answer.

## Signature

```
func slackCall(ctx context.Context, key, method string, with url.Values, out any) error
```

## Source

```
func slackCall(ctx context.Context, key, method string, with url.Values, out any) error {
	var raw json.RawMessage
	if err := getJSON(ctx, "Slack", slackAPI+"/"+method+"?"+with.Encode(), bearer(key), &raw); err != nil {
		return err
	}
	var said struct {
		OK            bool
		Error, Needed string
	}
	if err := json.Unmarshal(raw, &said); err != nil {
		return fmt.Errorf("Slack sent something that cannot be read: %w", err)
	}
	if said.OK {
		return json.Unmarshal(raw, out)
	}
	switch said.Error {
	case "invalid_auth", "not_authed", "account_inactive", "token_revoked", "token_expired":
		return refused("Slack", 401, said.Error)
	case "missing_scope":
		return fmt.Errorf("the Slack app lacks a permission: %s. Add it under OAuth & Permissions, install the app again, and connect with its new token", said.Needed)
	case "channel_not_found", "not_in_channel":
		return errors.New("Slack cannot find this channel, or you are not in it")
	case "ratelimited":
		return refused("Slack", 429, "")
	}
	return fmt.Errorf("Slack answered: %s", said.Error)
}
```

## Called from

- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/slack.go, lines 30 to 56](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go#L30-L56)

## See also

- [ui/internal/connect/slack.go](../source/ui-connect-slack.md)
