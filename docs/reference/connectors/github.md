# GitHub connector

[Documentation](../README.md) · Connectors

Shows your open issues and pull requests, or reads one with its comments.

## Connect it once

On GitHub, generate a fine-grained personal access token. Give it read access to Issues and to Pull requests, and nothing else.

[https://github.com/settings/personal-access-tokens/new](https://github.com/settings/personal-access-tokens/new)

In the app window, open Plugins and choose GitHub. In a terminal:

```
fenvyr connect github
```

You are asked for: Personal access token.

## Use it

```
/github [owner/name | owner/name#12 | link | words]
```

From a terminal or a script:

```
fenvyr github [owner/name | owner/name#12 | link | words]
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to GitHub

Only what you type after the command, to find what you ask for. Fenvyr reads from GitHub and changes nothing there. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted. If you set the variable `GITHUB_TOKEN`, its key is used while none is connected here.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect github
```

[Source: ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
