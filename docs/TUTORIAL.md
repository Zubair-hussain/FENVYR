# Tutorial

Eleven short lessons. The first ten match a video in [`videos/`](../videos).

## 1. Open a project

```powershell
fenvyr C:\code\shop
```

Fenvyr reads the project and tells you how many files and lines it found. Type a question, paste an error, or type `/` to see every command. If you prefer a window to a terminal, use `fenvyr app C:\code\shop`.

## 2. Set it up once

The [install command](INSTALL.md) for Windows, macOS or Linux gets the programs and the model. After that you can switch the internet off.

## 3. Find errors

```
/errors
```

You get every error with its file, line, the code and a hint. Below that is a list of what was checked and, just as important, what was **not** checked.

The first time, builds are off. A build can run code that belongs to the project (a Rust `build.rs`, for example), so Fenvyr asks first. If you trust the project:

```
/trust
```

## 4. Fix errors

```
/fix                  every error
/fix src/main.rs:13   one error
/undo                 take the newest fix back
```

Every change is shown as a diff, together with what proved it. Read it before you keep it: a program that compiles can still be wrong.

## 5. Fix code that runs but gives the wrong answer

No compiler can see this kind of mistake, but a test can:

```
/fix run node price.test.js
/fix run go test ./...
/fix run python test_calc.py
```

Fenvyr runs the command, follows the failure to the code that caused it, and repairs it until the command passes. If fixing one bug uncovers the next, it carries on. If the command never passes, every change is taken back.

## 6. Audit with /sightaud

sightaud is a plugin that comes with Fenvyr.

```
/sightaud
/sightaud src/api
```

From a script, with a report or for GitHub code scanning:

```powershell
fenvyr sightaud --format md > audit.md
fenvyr sightaud --format sarif > audit.sarif
fenvyr sightaud --fail-on high
```

To silence one finding, add a comment with the rule's name on the same line or the line above: `// sightaud:ignore J001`.

## 7. Search

```
/search where is the login token checked     best matches first
/find db.query(                              exact text
/symbol ListenAndServe                       where a name is defined
```

## 8. Understand an error

Paste the whole message. Fenvyr shows the lines of your project it points to, then the offline documentation, then the model's view, which is marked because it can be wrong.

```
/explain src/main.rs:17
/docs E0382
/docs strings.Split
/docs python for loop
```

Add your own notes or a framework's documentation, and they are searched too:

```powershell
fenvyr docs --add C:\docs\react
```

## 9. Use the app window

```powershell
fenvyr app C:\code\shop
```

The same features in a window. Projects and past chats are on the left, the conversation is in the middle, and changed code, files and pictures open on the right. You can drop or paste a picture into the message box to edit it. The page is only reachable from your own computer and needs the key in its link.

## 10. Make pictures and videos

Run [setup with Create](INSTALL.md#install) once, and install [ffmpeg](https://ffmpeg.org) for videos and 4K. Then describe what you want, in any chat:

```
/image a red fox with a lantern in a snowy forest, 4k, wide
/edit make it sunrise
/video 20s the fox finds its way home
```

A plain sentence works too: "draw a red fox in the snow". Everything is saved in the `Fenvyr` folder in your home folder.

For a video, the chat model writes the scenes, the picture model draws them, and ffmpeg adds camera moves, captions and your music. You can also use pictures you already have, which takes seconds. In a chat, type `/video 20s the way home --pictures one.png,two.png`. From a script:

```powershell
fenvyr video "the fox finds its way home" --pictures one.png,two.png --music song.mp3 --seconds 20
```

## 11. Add a plugin

A plugin is a folder with a `plugin.json`. This one adds `/names`:

```json
{
  "name": "names",
  "version": "1.0.0",
  "about": "Suggests clearer names for one file",
  "kind": "prompt",
  "command": "names",
  "args": "file",
  "system": "You suggest clearer names for variables and functions. At most five, each with a reason.",
  "prompt": "Suggest better names.\n\n{file}"
}
```

```powershell
fenvyr plugin add C:\plugins\names
fenvyr plugin off names
fenvyr plugins
```

There are three kinds: `audit` (a list of rules, like sightaud), `prompt` (instructions for the model) and `run` (a program). Look at [`plugins`](../plugins) for examples. A plugin of the kind `run` can do anything a program can, so add only the ones you trust.

`prompt` texts may hold `{text}` (what was typed), `{file}` (a source file with line numbers) or `{input}` (a text, or a file that holds it). `"model": "words"` uses the general model instead of the one for code. An `audit` plugin with `"alone": true` runs only with its own command, and not as part of `/sightaud`.

### Call a skill from Claude Code or Codex

Skills are instructions that other people wrote and shared on GitHub. Type a slash, the name and what you want:

```text
/frontend-design a landing page for a coffee shop
/skills landing page
```

The first call downloads one text file from GitHub, and after that it works offline. [The list of skills](SKILLS.md) has every name and says what does not work.

## 12. Connect an online service

This step is optional. Fenvyr does everything above without it.

```powershell
fenvyr connect openai
fenvyr openai "What does @src/main.rs do?"
fenvyr disconnect openai
```

The first line tells you where to get a key and asks for it. In the window, use **Plugins**, then **Connect**. There are eight: `claude`, `openai`, `figma`, `canva`, `github`, `gitlab`, `notion` and `slack`. Canva has no personal keys, so you make a small app of your own in its Developer Portal first, and Slack needs an app for your own workspace: the window explains how. Where a service lets you choose what a key may do, let it only read: Fenvyr does not change anything in your designs, projects, pages or channels. The keys stay in `~/.fenvyr/connect.json`, which only your user can read on macOS and Linux. They are not encrypted.

Files that usually hold secrets, such as `.env`, are never sent, even if you name them.

## 13. Use it in scripts

Every command works without the interface, and `--json` gives output that other programs can read. Exit codes: `0` is fine, `1` means errors were found or left, `2` means the command could not run.

```powershell
fenvyr errors --json
fenvyr fix --all --no-model
fenvyr sightaud --fail-on critical
```
