# Claude connector

[Documentation](../README.md) · Connectors

Ask Claude, by Anthropic. Name files with @ to send them along.

## Connect it once

Create a key in the Claude Console. Anthropic bills your account for what you use.

[https://platform.claude.com/settings/keys](https://platform.claude.com/settings/keys)

In the app window, open Plugins and choose Claude. In a terminal:

```
fenvyr connect claude
```

You are asked for: API key.

## Use it

```
/claude question @file
```

From a terminal or a script:

```
fenvyr claude question @file
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to Claude

Your question, the files you name with @, and the earlier questions and answers of the same chat with it. Files that usually hold secrets are refused. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted. If you set the variable `ANTHROPIC_API_KEY`, its key is used while none is connected here.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect claude
```

[Source: ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
