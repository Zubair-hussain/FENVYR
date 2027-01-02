# Notion connector

[Documentation](../README.md) · Connectors

Finds your pages, and reads one.

## Connect it once

In Notion&#x27;s developer portal, make a new connection with an API token. Under Configuration let it only read content and copy the token, and under Content access choose the pages it may see.

[https://app.notion.com/developers/connections](https://app.notion.com/developers/connections)

In the app window, open Plugins and choose Notion. In a terminal:

```
fenvyr connect notion
```

You are asked for: API token.

## Use it

```
/notion [words | link to a page]
```

From a terminal or a script:

```
fenvyr notion [words | link to a page]
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to Notion

Only what you type after the command, to find what you ask for. Fenvyr reads from Notion and changes nothing there. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted. If you set the variable `NOTION_TOKEN`, its key is used while none is connected here.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect notion
```

[Source: ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)
