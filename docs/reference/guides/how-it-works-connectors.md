# Connectors

[Documentation](../README.md) · How it works

`ui/internal/connect` talks to Claude, OpenAI, Figma, Canva, GitHub, GitLab, Notion and Slack. It sits in front of the engine, which has no part in it. A connector runs only after the user connected it and typed its command. It sends the text after the command. Claude and OpenAI also get the files named with `@`, and the earlier turns with the same service in that chat. The others are only read from. Files outside the project and files that usually hold secrets are refused. A key is never sent back to the window.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
