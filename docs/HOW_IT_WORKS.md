# How it works

Fenvyr finds errors with your compilers, asks a local model for a change, and keeps the change only if the same compiler accepts it.

![Diagram: the interface sends requests to the Rust engine, which uses your files, your compilers, the offline manuals and a local model, all inside your computer](../site/diagrams/architecture.svg)

The interface and the engine are two programs, so a crash in one does not freeze the other. They talk in JSON lines: see `engine/src/serve.rs`.

## Reading millions of lines

`engine/src/index.rs`

1. All processor cores read the project at once, following `.gitignore`.
2. For each file it keeps a list of words (with the parts of compound names, so `parseHttpHeader` is found by `header`) and the functions and types it defines.
3. Everything goes into one file, `.fenvyr/index.bin`.
4. Next time, only files whose size or date changed are read again.

Files over 2 MB are skipped and counted. They are nearly always generated.

An exact search uses the word list to rule out files, then reads the remaining ones from disk. What it shows is what the file says now, not a stale copy.

## Finding errors

`engine/src/diag.rs`

| Order | Method | Runs |
|---|---|---|
| 1 | Built-in checks: unclosed brackets, strings and comments, and mistakes in JSON files | Always |
| 2 | Syntax parsers: Node.js and Python parse the file without running it, clang or gcc with `-fsyntax-only`, javac | If installed |
| 3 | Full builds: `cargo check`, `go build` and `go vet`, `tsc` | If installed, and you trusted the folder |
| 4 | A command of yours, such as your tests | When you ask with `/fix run` |

The model is **not** asked to find errors. Small models report problems that are not there, and a compiler does not.

## Fixing errors: one method, then the next

`engine/src/fix.rs`

![Diagram: a compiler or test finds the error, up to four methods suggest a change, the same tool checks it, and the change is kept or taken back](../site/diagrams/repair.svg)

| Method | What it does | Similar in spirit to |
|---|---|---|
| `compiler` | Applies the fix the compiler marked as safe. No model | IDE quick fixes |
| `patch` | Shows the model the error and a few lines around it | Small patch edits |
| `context` | Adds the whole function, related definitions from the index, and the offline guide | Editors that search the codebase first |
| `loop` | The model explains the cause, tries, reads why the try failed, and tries again, three times | Agents that work in a loop |

Coding tools such as Claude Code, Codex and Cursor are known for these general ideas. Fenvyr does not contain their code or call their services: every method here is its own, and all of them use the model on your computer.

After **every** attempt the change is written to disk and checked by the same tool that found the error. It is taken back if:

- the error is still there, or a new one appears in the changed lines
- it deletes working code, or rewrites far more than needed
- it hides the problem, with `@ts-ignore`, `as any`, `#[allow]`, `todo!()` and similar

The old version is saved first, so `/undo` works even after a crash. It refuses to overwrite a file you have edited since.

## Answering from documentation, not the internet

`engine/src/docs.rs` looks in five places: the built-in guide (`knowledge/errors.md`), `rustc --explain`, `go doc`, the [language manuals](languages), and any folder you add.

The manuals are the official ones, split so that each topic has its own page. `release/manuals.py` builds them from the projects that write them, and a release carries them in one file, `docs/manuals.pack`. A question that names a language is answered only from that language. Tutorials and language references come before rare parts.

## Pictures and videos

`engine/src/create.rs`

- **Picture**: stable-diffusion.cpp draws with FLUX.2 klein 4B in four steps. For 4K, ffmpeg enlarges the drawing and sharpens it. That makes a clean large picture, but it adds no new detail.
- **Edit**: the same model gets your picture together with your words.
- **Video**: the chat model writes the scenes and captions, each scene is drawn, and ffmpeg adds the camera moves, the changes between scenes, the captions and your music.

Only one large model is in memory at a time, so a 4 GB graphics card is enough. If Windows resets the card in the middle of a drawing, Fenvyr waits and tries once more with gentler settings.

## Plugins

`engine/src/plugin.rs` reads a `plugin.json` from `plugins/` and from `~/.fenvyr/plugins`. A plugin cannot take the name of a built-in command or read files outside its own folder. The app window can switch plugins on and off, but only the command line can add one.

## Skills

`engine/src/skill.rs` calls skills that were written for Claude Code and Codex. The program contains `skills/catalog.json`: names, short descriptions and one exact commit for each repository, but no texts. The first call downloads one `SKILL.md` from that commit on GitHub with curl and keeps it in `~/.fenvyr/skills`. The request holds the address of the file and nothing of yours. The text is only given to the model: scripts, hooks and tools of a skill are not downloaded or run. `scripts/build_skills.py` makes the catalog and [the list of skills](SKILLS.md).

## Connectors

`ui/internal/connect` talks to Claude, OpenAI, Figma, Canva, GitHub, GitLab, Notion and Slack. It sits in front of the engine, which has no part in it. A connector runs only after the user connected it and typed its command. It sends the text after the command. Claude and OpenAI also get the files named with `@`, and the earlier turns with the same service in that chat. The others are only read from. Files outside the project and files that usually hold secrets are refused. A key is never sent back to the window.

## Updates

After every change of the program on `main` that passes all checks, `scripts/next_version.py` picks the next number, and the workflow tags and publishes it. `ui/internal/update` reads the number of the newest release from GitHub. When the user agrees, it downloads the archive, compares its SHA-256 with the published one, and swaps the files one by one. If a step fails, everything goes back. The hash protects against damaged downloads; that the file comes from the project rests on GitHub and HTTPS. The new version takes over the address and the key of the open window.

## The sightaud plugin

`plugins/sightaud/rules.json` has 56 rules, and `engine/src/audit.rs` runs them. Comments, and usually the contents of strings, are blanked out first, so a rule about `eval(` does not react to the word in a comment. Every rule has an example it must catch and one it must not, and the tests run both.

## The watchdog

`engine/src/watchdog` keeps Fenvyr from overloading the computer, and your text from leaving it. It is a set of fixed rules, not a language model: a model would need the processor and the graphics card it has to protect. It is always on.

Each file in `circuits/` judges one thing:

| Circuit | What it does |
|---|---|
| Processor | Keeps Fenvyr and the programs it starts below 80% of the whole processor, and lower when other programs are busy |
| Graphics card | Gives models short breaks, so that the card stays near 80% on average. Peaks of a few seconds can be higher |
| Heat | Slower from 80 °C, and the work ends at 90 °C. New work waits until the computer is cool |
| Memory | Ends the work before the memory is full, at 4% |
| Disk | No new pictures or videos with less than 1 GB free |
| Battery | Without the charger nothing goes above 50%, and no drawing starts below 20% |
| Network | Looks at the connections of the language and picture models about once a second, and ends one that contacts another computer |
| Secrets | Hides passwords and keys in your environment from compilers, plugins and models. A command of your own, as in `/fix run npm test`, still gets them |

`/watchdog`, or Watchdog in the sidebar of the app window, shows what each circuit measures. `/watchdog cpu 60`, `gpu 60` and `heat 75` change a limit: 20 to 90 percent, and 60 to 85 °C. The limits are in `~/.fenvyr/watchdog.json`, where `keep_env` can list names that should not be hidden, such as the token of a private package registry.

`~/.fenvyr/logs/watchdog.log` says what was done, in numbers only. It never holds your questions, code or file names, stays below about 1 MB and is not sent anywhere.

What it cannot do: it does not control other programs. Windows tells the temperature of the processor only to administrators, so there only the graphics card's is known. The load of a graphics card is read from NVIDIA cards everywhere, from AMD cards on Linux, and on a Mac. Elsewhere models get breaks of a fixed length. A connection of a few milliseconds can be missed.

## Safety

- The engine makes no network requests except to the language model on `127.0.0.1`, to GitHub for the text of a skill the first time you call it, and to the cloud models if you connected them. The model server on this computer uses a random port and a random key. Tools it runs for you, such as `cargo`, can download your project's dependencies.
- The interface goes online for three things: services the user connected, the pages opened in the browser panel, and the check for a new version.
- Builds and commands only run in folders you trusted.
- Every request of the app window carries a code of its own: an HMAC-SHA256 over the time, a random number, the address and the hash of its content. The key behind it is new at every start and is never sent, so a code that somebody copies is useless: it works once, for that request only, and for one minute. The app also checks the address on every request, and never treats project text as HTML.
- Control codes are removed from project text before it reaches your terminal.
- Secrets found by the audit are never printed.
