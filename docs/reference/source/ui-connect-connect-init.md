# init in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func init()
```

## Source

```
func init() {
	claude.run, openai.run, figma.run, canva.run = askClaude, askOpenAI, readFigma, useCanva
	github.run, gitlab.run, notion.run, slack.run = useGitHub, useGitLab, useNotion, useSlack
	Services = []*Service{claude, openai, figma, canva, github, gitlab, notion, slack}
}
```

[ui/internal/connect/connect.go, lines 71 to 75](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L71-L75)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
