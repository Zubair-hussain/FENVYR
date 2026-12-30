# Fenvyr

**A free assistant that fixes code, draws pictures and makes short videos, with models on your own computer.**

**[Visit the website](https://zubair-hussain.github.io/FENVYR/)** · **[Watch the 30-second film](https://zubair-hussain.github.io/FENVYR/#film)** · **[Download](https://github.com/Zubair-hussain/FENVYR/releases/latest)**

![The app window after fixing errors in a Rust project](docs/app.png)

![The same work in the terminal](docs/terminal.png)

- **Draws and edits pictures**, up to 4K, and turns them into short videos with captions and music
- **Finds errors** with real compilers, and always tells you what it could not check
- **Fixes them** with three methods in a row. If one fails, the next one tries. Only changes that pass a check are kept, and `/undo` takes them back
- **Grows with plugins**. Two come with it: `/sightaud` checks security with 56 rules and no model, and `/review` reviews a file
- **Searches millions of lines**: 11.26 million lines in about 1.4 seconds
- **Talks about anything**, and answers code questions from documentation on your computer, not from the internet
- **Free**: MIT license, no account, no key, no cloud service

The engine is written in Rust. The interface, a terminal app and an app window, is written in Go.

## Start

**Windows**, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.ps1 | iex
```

**macOS and Linux**, in a terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.sh | sh
```

**With npm**, on any of them:

```sh
npm install -g fenvyr
fenvyr setup
```

This installs the program in your user folder and downloads the model for code, 1.1 GB. Then open a new terminal and start it in your project:

```sh
fenvyr path/to/your/project
```

Pictures, videos and chat are 5.3 GB more: see [docs/INSTALL.md](docs/INSTALL.md), which also explains how to build it yourself.

| System | Programs | State |
|---|---|---|
| Windows 10 and 11, 64-bit | ready-made | Used and tested on Windows 10 |
| Linux, x64 and arm64 | ready-made | New. Reports are welcome |
| macOS, Apple chip | ready-made | New. Reports are welcome |
| macOS, Intel chip | ready-made, with `brew install llama.cpp` first | New. No ready-made picture model runner |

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
| `/plugins` | see your plugins |

`fenvyr app` opens the same thing in a window. Every command also works in scripts: `fenvyr sightaud --fail-on high`.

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

It has **not** been compared with Claude, Codex or Cursor. They use far larger models and will solve much harder problems. Fenvyr's strengths are that it is private, free and offline, and that it checks its own work. Full results and the failures are in [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

**Know its limits**

- 4K pictures are drawn smaller and then enlarged, so they are sharp but do not hold more detail than the original drawing.
- Pictures work a small graphics card hard. Update its driver and save your work first: on the test laptop, Windows crashed once while a video was being made, and a video made only from a description has not been finished there yet.
- Videos are moving pictures: drawn scenes with camera moves, captions and music. The people and animals in them do not walk or talk.
- It is good at small, local mistakes. Changes across several places usually fail, and it tells you so.
- A fix that compiles can still be wrong. Read the change before you keep it.
- Explanations come from a small model and can be wrong. They are marked.
- The audit shows where to look. A clean result does not prove a project is safe.

## How it works

Compilers find the error, the index finds the related code, the model suggests a change, and the compiler decides whether to keep it. The details are in [docs/HOW_IT_WORKS.md](docs/HOW_IT_WORKS.md).

```
engine/      Rust: index, errors, fixes, plugins, documentation, pictures, videos
ui/          Go: terminal app and app window
plugins/     sightaud and review. Yours go in ~/.fenvyr/plugins
knowledge/   the offline error guide
bench/       the benchmark, with every task and result
examples/    small projects with mistakes, to try it on
site/        the landing page: open site/index.html in a browser
videos/      the intro film, eleven lessons, and the scripts that make them
release/     the Hugging Face dataset and the Kaggle training notebook
```

## Contribute

Adding an audit rule takes one line and is tested for you. A plugin is a folder with one small file: see [the tutorial](docs/TUTORIAL.md#11-add-a-plugin). See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE). Code uses [Qwen2.5-Coder 1.5B](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF) and chat uses [Qwen3 4B](https://huggingface.co/Qwen/Qwen3-4B-GGUF), both by the Qwen team. Pictures use [FLUX.2 klein 4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B) by Black Forest Labs. All three are under Apache-2.0. They run with [llama.cpp](https://github.com/ggml-org/llama.cpp) and [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
