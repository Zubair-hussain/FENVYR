# Connect an online service

[Documentation](../README.md) · Tutorial

This step is optional. Fenvyr does everything above without it.

```
fenvyr connect openai
fenvyr openai "What does @src/main.rs do?"
fenvyr disconnect openai
```

The first line tells you where to get a key and asks for it. In the window, use **Plugins**, then **Connect**. There are eight: `claude`, `openai`, `figma`, `canva`, `github`, `gitlab`, `notion` and `slack`. Canva has no personal keys, so you make a small app of your own in its Developer Portal first, and Slack needs an app for your own workspace: the window explains how. Where a service lets you choose what a key may do, let it only read: Fenvyr does not change anything in your designs, projects, pages or channels. The keys stay in `~/.fenvyr/connect.json`, which only your user can read on macOS and Linux. They are not encrypted.

Files that usually hold secrets, such as `.env`, are never sent, even if you name them.

[Source of this page: docs/TUTORIAL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TUTORIAL.md)
