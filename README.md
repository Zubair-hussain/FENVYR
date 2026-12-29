# Fenvyr

**A free assistant that fixes code, draws pictures and makes short videos, with models on your own computer.**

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

