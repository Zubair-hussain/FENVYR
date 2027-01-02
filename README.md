# Fenvyr

**A free, open-source coding assistant for Windows, macOS and Linux. It finds errors with your own compilers, repairs them with a model on your computer, and keeps a change only if the same check passes afterwards.**

[Website](https://zubair-hussain.github.io/FENVYR/) · [Try it in your browser](https://zubair-hussain.github.io/FENVYR/try.html) · [How to install](#how-to-install) · [Tutorial](docs/TUTORIAL.md) · [30-second film](https://zubair-hussain.github.io/FENVYR/videos/intro.mp4) · [Download](https://github.com/Zubair-hussain/FENVYR/releases/latest)

[![A painted fox beside a laptop, and the text: The coding assistant that runs on your own computer](site/share.jpg)](https://zubair-hussain.github.io/FENVYR/)

- It finds errors with real compilers, and tells you what it could not check.
- It tries up to four repair methods in a row. `/undo` takes a change back.
- It answers code questions from 18,057 pages of official manuals, without the internet.
- `/sightaud` checks a project with 56 security rules and needs no model.
- A ranked search through 11.26 million lines takes about 1.4 seconds on a laptop from 2017.
- It draws pictures and turns them into short videos.
- Twelve plugins come with it: architecture, tests, SEO, accessibility, human-sounding text, posts, pictures and videos.
- It calls 1,721 [skills from 100 popular repositories](docs/SKILLS.md) made for Claude Code and Codex: type `/` and the name.
- A watchdog keeps the processor, graphics card, heat and battery within limits, and ends a model that contacts another computer.
- It is MIT licensed, and needs no account or key. If you have an account with Claude, OpenAI, Figma, Canva, GitHub, GitLab, Notion or Slack, you can [connect it](#plugins-and-connectors). Stronger [cloud models](docs/CLOUD.md) are a paid extra, and nothing is sent to them before you connect a key.

## How to install

### 1. Run one line

**Windows 10 and 11**, in PowerShell:

```powershell
irm https://unpkg.com/fenvyr/install.ps1 | iex
```

**macOS and Linux**, in a terminal. On a Mac with an Intel chip, run `brew install llama.cpp` first.

```sh
curl -fsSL https://unpkg.com/fenvyr/install.sh | sh
```

**With npm**, on any system with Node.js 18 or newer:

```sh
npm install -g fenvyr
fenvyr setup
```

This puts the program in your user folder and downloads the model for code, 1.1 GB. Every file is checked against a known hash, and you are not asked for a password.

### 2. Check it

Open a new terminal, so that it knows the new command:

```sh
fenvyr --version
```

### 3. Start it in your project

```sh
fenvyr path/to/your/project
```

For a window instead of the terminal, use `fenvyr app path/to/your/project`. Then type `/fix`.

![The Fenvyr window after repairing three of four errors in a Rust project, with the changed lines on the right](docs/app.png)

### Update, remove and options

Fenvyr tells you when a new version is ready. Click **Update now** in the window, type `/update`, or run `fenvyr update`. Version 0.1.2 and older do not ask yet: run the same line again once. To remove Fenvyr, delete the folder `.fenvyr` in your user folder; on macOS and Linux also delete `fenvyr` and `fenvyr-engine` in `~/.local/bin`. The [install guide](docs/INSTALL.md) has the smaller model for slow computers, pictures and videos (5.3 GB more), settings and building it yourself.

| System | Needs | Tested |
|---|---|---|
| Windows 10 and 11, 64-bit | Nothing else | Built and used on Windows 10, tested on every release |
| macOS, Apple chip | Nothing else | [On a Mac at GitHub](https://zubair-hussain.github.io/FENVYR/videos/mac-test.mp4), on every release |
| macOS, Intel chip | `brew install llama.cpp` | Built, not run yet |
| Linux, x64 and arm64 | Ubuntu 22.04 or similar | On every release |

[How Fenvyr is tested](docs/TESTING.md) shows the recordings.

## Use

| Type | To |
|---|---|
| `/errors` | find every error in the project |
| `/fix` or `/fix src/main.rs:13` | fix all errors, or one |
| `/fix run go test ./...` | fix code until your tests pass |
| `/undo` | take back the newest fix |
| `/image a red fox in the snow, 4k` | draw a picture |
| `/edit make it sunrise` | change the newest picture |
| `/video 20s the fox finds its way home` | make a short film |
| `/chat` and any question | talk about anything |
| `/sightaud` | check security and risky code |
| `/explain src/main.rs:17`, or paste an error | understand it |
| `/search where is the token checked` | find code by what it is about |
| `/find text` and `/symbol name` | find exact text, or a definition |
| `/docs python for loop` | read the [official manuals](docs/languages) offline |
| `/frontend-design a page for a bakery` | call a [skill made for Claude Code and Codex](docs/SKILLS.md) |
| `/skills` | find one |
| `/plugins` | see your plugins |
| `/cloud` | connect the [cloud models](docs/CLOUD.md), or see how much of your plan is used |
| `/watchdog` | see how busy and hot the computer is, and change the limits |

### Plugins and connectors

| Type | To |
|---|---|
| `/architect an app for bakery orders` | plan its parts, data, choices and risks |
| `/diagram how a login works` | get a diagram in Mermaid |
| `/tests src/cart.py` | get tests for one file. Run them before you trust them |
| `/seo` and `/access` | check web pages for search engines, and for everyone who uses them. No model needed |
| `/humanize about.md` | make stiff text sound like a person wrote it |
| `/post`, `/youtube` | get a post about your work, or titles, chapters and tags for a video |
| `/picture`, `/storyboard` | get descriptions to draw, or a video planned shot by shot |
| `/claude`, `/openai` and a question | ask an online model. `@src/cart.py` sends that file along |
| `/figma` and a link | read a design, and save a picture of it |
| `/canva poster` | find your designs, and save one as a picture or a video |
| `/github` and `/gitlab` | see your open issues and the changes waiting to be merged. `/github owner/name#12` reads one with its comments |
| `/notion plan` | find your pages. With a link, read one |
| `/slack #general` | read the latest messages of a channel |

The last six rows are connectors, and they only read. They are off until you connect them with your own account, under Plugins in the window or with `fenvyr connect NAME`. Claude and OpenAI bill your account for what you use. A service gets only what you write after its command. Claude and OpenAI also get the files you name with `@`, and your earlier messages to them in the same chat.

`fenvyr app` opens the same thing in a window. Every command also works in scripts: `fenvyr sightaud --fail-on high`.

Every command, setting, audit rule, error and source file has its own page in [the documentation](docs/reference/README.md).

New here? Follow the [tutorial](docs/TUTORIAL.md), or watch the eleven short [videos](videos). They were recorded from real runs on the projects in [`examples`](examples).

## Languages

| | Find errors | Audit | Search and symbols |
|---|---|---|---|
| Rust, Go | Full, with cargo and go | Yes | Yes |
| JavaScript, Python | Syntax, and anything your tests catch | Yes | Yes |
| TypeScript, React (`.tsx`, `.jsx`) | Full, with `typescript` in the project | Yes | Yes |
| C, C++ | Full, with clang or gcc | Yes | Yes |
| Java | Full, with javac | Yes | Yes |
| C#, Kotlin, PHP, Ruby, Swift, Shell | Basic or none | Some rules | Mostly |

The compiler checks for C, C++, Java and TypeScript types are written, and their output parsers are tested, but they have not been run against the real compilers yet. Reports are welcome.

## How good is it?

On 24 small mistakes in JavaScript, Python, Rust and Go that were not used for tuning, judged by hidden tests:

| | Found | Really repaired | Looked repaired but wrong |
|---|---|---|---|
| 1.5B model (the default) | 24 | **20** | 2 |
| 0.5B model | 24 | **14** | 4 |

The small model has since been replaced by [Fenvyr Coder 0.5B](https://huggingface.co/zubairH123/fenvyr-coder-0.5b), trained for repairs. In a separate run it repaired 18 of these tasks, and the old one 14.

Trying more methods did not raise this score: the first method alone repaired 21. The tasks are only a few lines long, and there are few of them.

It has **not** been compared with Claude, Codex or Cursor. They use far larger models and will solve much harder problems. Fenvyr is private, free and offline, and it checks its own work. Full results and the failures are in [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

**Know its limits**

- 4K pictures are drawn smaller and then enlarged, so they are sharp but do not hold more detail than the original drawing.
- Pictures work a small graphics card hard. Update its driver and save your work first: on the test laptop, Windows crashed once while a video was being made, and a video made only from a description has not been finished there yet.
- Videos are moving pictures: drawn scenes with camera moves, captions and music. The people and animals in them do not walk or talk.
- It is good at small, local mistakes. Changes across several places usually fail, and it tells you so.
- A fix that compiles can still be wrong. Read the change before you keep it.
- Explanations come from a small model and can be wrong. They are marked.
- The audit shows where to look. A clean result does not prove a project is safe.

## How it works

![Diagram: a compiler or test finds the error, up to four methods suggest a change, the same tool checks it, and the change is kept or taken back](site/diagrams/repair.svg)

Compilers find the error, the index finds the related code, the model suggests a change, and the compiler decides whether to keep it.

![Diagram: the interface sends requests to the Rust engine, which uses your files, your compilers, the offline manuals and a local model, all inside your computer](site/diagrams/architecture.svg)

The engine is written in Rust, and the terminal app and the window in Go. The details are in [docs/HOW_IT_WORKS.md](docs/HOW_IT_WORKS.md).

```
engine/      Rust: index, errors, fixes, plugins, documentation, pictures, videos
ui/          Go: terminal app and app window
plugins/     the plugins that come with it. Yours go in ~/.fenvyr/plugins
skills/      the list of popular skills that can be called by name
knowledge/   the offline error guide
bench/       the benchmark, with every task and result
examples/    small projects with mistakes, to try it on
site/        the landing page: open site/index.html in a browser
videos/      the intro film, eleven lessons, and the scripts that make them
release/     the Hugging Face dataset and the Kaggle training notebook
```

## Questions

**Does my code leave my computer?** Not by itself. Only if you connect an online service, and then only the files you name for it. Fenvyr also asks GitHub for the number of the newest version, and sends nothing about you with it. Tools it starts for you, such as cargo, can still download your project's own dependencies.

**Does it work without the internet?** Yes, after the installation. Only the paid cloud models need it. Only the first call of a [skill](docs/SKILLS.md) downloads its text from GitHub.

**What computer do I need?** 8 GB of memory and 2 GB of disk space. Pictures, videos and chat need 16 GB of memory and 5.3 GB more disk space. A graphics card is optional.

**Is there a summary for language models?** Yes, in [llms.txt](llms.txt), and all guides in one file at [llms-full.txt](https://zubair-hussain.github.io/FENVYR/llms-full.txt).

## Contribute

Adding an audit rule takes one line and is tested for you. A plugin is a folder with one small file: see [the tutorial](docs/TUTORIAL.md#11-add-a-plugin). See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE). Code uses [Qwen2.5-Coder 1.5B](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF) and chat uses [Qwen3 4B](https://huggingface.co/Qwen/Qwen3-4B-GGUF), both by the Qwen team. Pictures use [FLUX.2 klein 4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B) by Black Forest Labs. All three are under Apache-2.0. They run with [llama.cpp](https://github.com/ggml-org/llama.cpp) and [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
