# Slack connector

[Documentation](../README.md) · Connectors

Lists your channels, and reads the latest messages of one.

## Connect it once

Make an app for your own workspace. Under OAuth &amp; Permissions, add these user token scopes: channels:read, channels:history, groups:read, groups:history, users:read. Install it, and copy the user token. Direct messages are never read.

[https://api.slack.com/apps](https://api.slack.com/apps)

In the app window, open Plugins and choose Slack. In a terminal:

```
fenvyr connect slack
```

You are asked for: User token, starts with xoxp.

## Use it

```
/slack [#channel | link to a channel]
```

From a terminal or a script:

```
fenvyr slack [#channel | link to a channel]
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to Slack

Only what you type after the command, to find what you ask for. Fenvyr reads from Slack and changes nothing there. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted. If you set the variable `SLACK_TOKEN`, its key is used while none is connected here.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect slack
```

[Source: ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)
