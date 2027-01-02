# Canva connector

[Documentation](../README.md) · Connectors

Finds your designs, and saves one as a picture or a video.

## Connect it once

Canva has no personal keys, so you make a small app of your own first. Create it in the Developer Portal, allow design:meta and design:content to be read, and add this redirect URL: http://127.0.0.1:3001/oauth/redirect. Then copy its client ID and secret here. Canva asks you to approve it in your browser.

[https://www.canva.com/developers/apps](https://www.canva.com/developers/apps)

In the app window, open Plugins and choose Canva. In a terminal:

```
fenvyr connect canva
```

You are asked for: Client ID, Client secret.

## Use it

```
/canva [words | save ID | film ID]
```

From a terminal or a script:

```
fenvyr canva [words | save ID | film ID]
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to Canva

Only what you type after the command, to find what you ask for. Fenvyr reads from Canva and changes nothing there. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect canva
```

[Source: ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
