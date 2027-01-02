# Figma connector

[Documentation](../README.md) · Connectors

Reads a design: layers, colours, fonts and texts, and saves a picture of a frame.

## Connect it once

In Figma, open Settings, then Security, and generate a personal access token that may read file content.

[https://www.figma.com/settings](https://www.figma.com/settings)

In the app window, open Plugins and choose Figma. In a terminal:

```
fenvyr connect figma
```

You are asked for: Personal access token.

## Use it

```
/figma link to a file or frame
```

From a terminal or a script:

```
fenvyr figma link to a file or frame
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to Figma

Only what you type after the command, to find what you ask for. Fenvyr reads from Figma and changes nothing there. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted. If you set the variable `FIGMA_TOKEN`, its key is used while none is connected here.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect figma
```

[Source: ui/internal/connect/figma.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go)
