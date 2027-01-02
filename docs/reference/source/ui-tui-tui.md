# ui/internal/tui/tui.go: source of Fenvyr

[Documentation](../README.md) · Source files

Package tui is the terminal interface.

## Functions

- [`New`](../source/ui-tui-tui-new.md) 
- [`Run`](../source/ui-tui-tui-run.md) Run shows the interface until the user leaves. It returns update.ErrRestart when a new version was installed.
- [`Init`](../source/ui-tui-tui-init.md) 
- [`findUpdate`](../source/ui-tui-tui-findupdate.md) findUpdate asks for the newest version now, and again every half hour.
- [`findTrust`](../source/ui-tui-tui-findtrust.md) 
- [`findPlugins`](../source/ui-tui-tui-findplugins.md) 
- [`findSkills`](../source/ui-tui-tui-findskills.md) 
- [`welcome`](../source/ui-tui-tui-welcome.md) welcome is the box at the top: who this is, where it works, and what to try.
- [`hang`](../source/ui-tui-tui-hang.md) hang writes text after a mark and keeps later lines aligned with the first.
- [`say`](../source/ui-tui-tui-say.md) say adds the assistant&#x27;s words, step adds what it did and what came of it.
- [`did`](../source/ui-tui-tui-did.md) 
- [`call`](../source/ui-tui-tui-call.md) 
- [`Update`](../source/ui-tui-tui-update.md) 
- [`key`](../source/ui-tui-tui-key.md) 
- [`hideKey`](../source/ui-tui-tui-hidekey.md) hideKey keeps the key for the cloud models off the screen.
- [`submit`](../source/ui-tui-tui-submit.md) 
- [`commands`](../source/ui-tui-tui-commands.md) commands lists the built-in commands and the ones plugins add.
- [`matches`](../source/ui-tui-tui-matches.md) 
- [`menuView`](../source/ui-tui-tui-menuview.md) 
- [`foot`](../source/ui-tui-tui-foot.md) foot is the part below the conversation: the work line, the input between two lines, and the command menu or the…
- [`layout`](../source/ui-tui-tui-layout.md) 
- [`View`](../source/ui-tui-tui-view.md) 

[ui/internal/tui/tui.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
