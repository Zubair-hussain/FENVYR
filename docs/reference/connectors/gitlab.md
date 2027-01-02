# GitLab connector

[Documentation](../README.md) · Connectors

Shows your open issues and merge requests, or reads one with its comments.

## Connect it once

On gitlab.com, generate a personal access token with the scope read_api, and nothing else. GitLab on a server of your own is not supported yet.

[https://gitlab.com/-/user_settings/personal_access_tokens](https://gitlab.com/-/user_settings/personal_access_tokens)

In the app window, open Plugins and choose GitLab. In a terminal:

```
fenvyr connect gitlab
```

You are asked for: Personal access token.

## Use it

```
/gitlab [group/name | group/name#12 | group/name!12 | link | words]
```

From a terminal or a script:

```
fenvyr gitlab [group/name | group/name#12 | group/name!12 | link | words]
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to GitLab

Only what you type after the command, to find what you ask for. Fenvyr reads from GitLab and changes nothing there. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted. If you set the variable `GITLAB_TOKEN`, its key is used while none is connected here.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect gitlab
```

[Source: ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
