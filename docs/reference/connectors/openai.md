# OpenAI connector

[Documentation](../README.md) · Connectors

Ask a GPT model, by OpenAI. Name files with @ to send them along.

## Connect it once

Create a key on the OpenAI platform. OpenAI bills your account for what you use.

[https://platform.openai.com/api-keys](https://platform.openai.com/api-keys)

In the app window, open Plugins and choose OpenAI. In a terminal:

```
fenvyr connect openai
```

You are asked for: API key.

## Use it

```
/openai question @file
```

From a terminal or a script:

```
fenvyr openai question @file
```

Write your own words, file or link after the command. Parts in [brackets] can be left out.

## What is sent to OpenAI

Your question, the files you name with @, and the earlier questions and answers of the same chat with it. Files that usually hold secrets are refused. Nothing is sent before you connect it and type its command.

## Where the key is kept

In `~/.fenvyr/connect.json` on your computer. The file is not encrypted. If you set the variable `OPENAI_API_KEY`, its key is used while none is connected here.

## Disconnect it

This removes the key from your computer.

```
fenvyr disconnect openai
```

[Source: ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
