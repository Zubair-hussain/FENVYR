# Install

Fenvyr installs with one line on Windows, macOS and Linux. It was built on Windows 10 with 16 GB of memory and an NVIDIA GTX 1050 (4 GB), and every release is [tested](TESTING.md) on Windows, on Linux and on a Mac with an Apple chip. The version for Macs with an Intel chip has not been run yet.

## What you need

| | |
|---|---|
| Disk space | 2 GB. With pictures, videos and chat: 8 GB |
| Memory | 8 GB or more. 16 GB for pictures and videos |
| Graphics card | Optional. Without one, answers are slower |
| Internet | Once, for setup. After that only for updates, new skills, services you connect and the paid [cloud models](CLOUD.md) |

## Install

**Windows**, in PowerShell:

```powershell
irm https://unpkg.com/fenvyr/install.ps1 | iex
```

**macOS and Linux**, in a terminal:

```sh
curl -fsSL https://unpkg.com/fenvyr/install.sh | sh
```

**With npm**, on any of them, if you have Node.js 18 or newer:

```sh
npm install -g fenvyr
fenvyr setup
```

The first line adds the command `fenvyr`. The second one downloads the model: add `--small` for the smaller one, `--large` for the larger one, or `--create` for pictures, videos and chat too. To update, run the first line again. The package is on [npm](https://www.npmjs.com/package/fenvyr) and on [GitHub Packages](https://github.com/Zubair-hussain/FENVYR/pkgs/npm/fenvyr) as `@zubair-hussain/fenvyr`. GitHub asks for a login there, even to read.

Then open a new terminal and run `fenvyr path/to/your/project`, or `fenvyr app path/to/your/project` for the window.

The script puts the programs in `~/.fenvyr/app` and downloads the model runner and the model for code. It checks every file against a known hash, asks for no password and installs nothing outside your user folder. Run it again to update. You can [read it](../install.sh) [first](../install.ps1).

### Updates

Fenvyr looks for a new version when it starts and every 15 to 30 minutes while it is open, and asks you before it installs one. In the window, click **Update now**: it checks the download against its hash, starts again and opens the chat you were in. In the terminal, type `/update`. Without the interface, run `fenvyr update`. To look, it asks GitHub for the number of the newest release. `FENVYR_NO_UPDATE=1` switches that off. Version 0.1.2 and older do not have this yet, so run the install line once more there. A copy you built yourself is never replaced.

| Option | Windows | macOS and Linux |
|---|---|---|
| Fenvyr Coder 0.5B, 0.4 GB, for slow computers. It makes [more mistakes](BENCHMARKS.md) | `~\.fenvyr\app\scripts\setup.ps1 -Small` | `~/.fenvyr/app/scripts/setup.sh --small` |
| Larger model, 4.7 GB, for 16 GB of memory or more. It is slower | `~\.fenvyr\app\scripts\setup.ps1 -Large` | `~/.fenvyr/app/scripts/setup.sh --large` |
| Also pictures, videos and chat, 5.3 GB more | `~\.fenvyr\app\scripts\setup.ps1 -Create` | `~/.fenvyr/app/scripts/setup.sh --create` |

If Windows says that running scripts is disabled, use `powershell -ExecutionPolicy Bypass -File` in front of the script.

Videos and 4K also need [ffmpeg](https://ffmpeg.org) on your PATH: `winget install ffmpeg`, `brew install ffmpeg` or `sudo apt install ffmpeg`.

### Good to know

- **Mac with an Intel chip:** the model runner has no ready-made program for it. Run `brew install llama.cpp` first. For pictures you have to build [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) yourself.
- **Mac with an Apple chip:** the graphics part of the chip is used without any setup.
- **Linux:** the model runner is built for Ubuntu 22.04 or newer, and the picture model runner for Ubuntu 24.04. Other systems of the same age usually work. The graphics card is used when a Vulkan driver is installed, and the processor when not.
- **Linux on arm64:** there is no ready-made picture model runner.

## Build it yourself

You need [Rust](https://rustup.rs) and [Go](https://go.dev/dl).

| | Windows | macOS and Linux |
|---|---|---|
| Build | `.\build.ps1` | `./build.sh` |
| Get the models | `.\scripts\setup.ps1` | `./scripts/setup.sh` |
| Start | `.\dist\fenvyr.exe C:\path\to\project` | `./dist/fenvyr path/to/project` |

## Use another model

Put any chat model in GGUF format in `~/.fenvyr/models`. Code uses the best coder model there, and chat uses the largest general one, unless you choose another with `/model NAME` or `--model NAME`. If your graphics card has 6 GB or more, try Qwen2.5-Coder 7B, which writes better code.

## Checkers

Fenvyr finds more errors when these are installed. It always tells you which checks did not run.

| Language | Tool | Without it |
|---|---|---|
| Rust | cargo | Unclosed brackets, strings and comments only |
| Go | go | Same |
| JavaScript | Node.js 22 or newer | Same |
| TypeScript, React | Node.js, and `typescript` in the project's `node_modules` | `.ts` syntax only. `.tsx` and `.jsx` need `typescript` |
| Python | Python 3 | Same as Rust |
| C, C++ | clang or gcc | Same as Rust |
| Java | javac | Same as Rust |

## How long pictures take

On a GTX 1050 with 4 GB, one picture takes about four minutes and an edit six to eight. A 20 second video from a description needs four new pictures, so allow about 20 minutes. From pictures you already have, it takes about 20 seconds. A newer card is much faster. Close games, videos and heavy browser tabs first: they share the card. If Fenvyr says that the graphics card stopped twice, restart the computer: after such a stop the card can stay slow until then.

**Update your graphics driver first, and save your work.** Drawing uses the whole card. On the laptop this was built on, with an NVIDIA driver from early 2023, Windows crashed once while a video was being made. Setting `FENVYR_IMAGE_DEVICE` or `FENVYR_GPU_LAYERS` changes which part of the computer does the work.

## Settings

| Variable | Meaning |
|---|---|
| `FENVYR_HOME` | Folder for models and settings. Default `~/.fenvyr` |
| `FENVYR_GALLERY` | Folder for pictures and videos. Default `~/Fenvyr` |
| `FENVYR_DEVICE` | Graphics device, such as `Vulkan1`. Chosen for you by default |
| `FENVYR_IMAGE_DEVICE` | Device that draws, such as `Vulkan0`. `CPU` uses the processor, which is much slower |
| `FENVYR_GPU_LAYERS` | `0` uses only the processor |
| `FENVYR_ENGINE` | Path of the engine program |
| `FENVYR_PORT` | Port of the app window. Random by default |
| `FENVYR_NO_UPDATE` | Set to `1` to stop looking for new versions |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `FIGMA_TOKEN`, `GITHUB_TOKEN`, `GITLAB_TOKEN`, `NOTION_TOKEN`, `SLACK_TOKEN` | Keys for the connectors, if you do not want to save them in Fenvyr |
| `FENVYR_CLAUDE_MODEL`, `FENVYR_OPENAI_MODEL` | Another model for `/claude` or `/openai` |
| `FENVYR_NO_BROWSER` | Set to `1` to stop the app window opening by itself |

## Remove it

Your pictures and videos are in `~/Fenvyr`: keep that folder if you want them. Then delete `~/.fenvyr`, and the `.fenvyr` folder inside each project you opened.

- **Windows:** also remove `.fenvyr\app` from your PATH: search for "environment variables" in the Start menu.
- **macOS and Linux:** also delete `~/.local/bin/fenvyr` and `~/.local/bin/fenvyr-engine`.
