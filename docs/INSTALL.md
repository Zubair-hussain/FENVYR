# Install

Used and tested on Windows 10 with 16 GB of memory and an NVIDIA GTX 1050 (4 GB). The versions for Linux and macOS are new: please report what does not work.

## What you need

| | |
|---|---|
| Disk space | 2 GB. With pictures, videos and chat: 8 GB |
| Memory | 8 GB or more. 16 GB for pictures and videos |
| Graphics card | Optional. Without one, answers are slower |
| Internet | Once, for setup. Never after that |

## Install

**Windows**, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.ps1 | iex
```

**macOS and Linux**, in a terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.sh | sh
```

Then open a new terminal and run `fenvyr path/to/your/project`, or `fenvyr app path/to/your/project` for the window.

The script puts the programs in `~/.fenvyr/app` and downloads the model runner and the model for code. It checks every file against a known hash, asks for no password and installs nothing outside your user folder. Run it again to update. You can [read it](../install.sh) [first](../install.ps1).

| Option | Windows | macOS and Linux |
|---|---|---|
| Smaller model, 0.5 GB, for slow computers. It makes [more mistakes](BENCHMARKS.md) | `~\.fenvyr\app\scripts\setup.ps1 -Small` | `~/.fenvyr/app/scripts/setup.sh --small` |
| Also pictures, videos and chat, 5.3 GB more | `~\.fenvyr\app\scripts\setup.ps1 -Create` | `~/.fenvyr/app/scripts/setup.sh --create` |

If Windows says that running scripts is disabled, use `powershell -ExecutionPolicy Bypass -File` in front of the script.

Videos and 4K also need [ffmpeg](https://ffmpeg.org) on your PATH: `winget install ffmpeg`, `brew install ffmpeg` or `sudo apt install ffmpeg`.

### Good to know

