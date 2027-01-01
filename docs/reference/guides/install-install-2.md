# Install: overview

[Documentation](../README.md) · Guides

**Windows**, in PowerShell:

```
irm https://unpkg.com/fenvyr/install.ps1 | iex
```

**macOS and Linux**, in a terminal:

```
curl -fsSL https://unpkg.com/fenvyr/install.sh | sh
```

**With npm**, on any of them, if you have Node.js 18 or newer:

```
npm install -g fenvyr
fenvyr setup
```

The first line adds the command `fenvyr`. The second one downloads the model: add `--small` for the smaller one, `--large` for the larger one, or `--create` for pictures, videos and chat too. To update, run the first line again. The package is on [npm](https://www.npmjs.com/package/fenvyr) and on [GitHub Packages](https://github.com/Zubair-hussain/FENVYR/pkgs/npm/fenvyr) as `@zubair-hussain/fenvyr`. GitHub asks for a login there, even to read.

Then open a new terminal and run `fenvyr path/to/your/project`, or `fenvyr app path/to/your/project` for the window.

The script puts the programs in `~/.fenvyr/app` and downloads the model runner and the model for code. It checks every file against a known hash, asks for no password and installs nothing outside your user folder. Run it again to update. You can [read it](https://github.com/Zubair-hussain/FENVYR/blob/main/install.sh) [first](https://github.com/Zubair-hussain/FENVYR/blob/main/install.ps1).

<table><tr><th>Option</th><th>Windows</th><th>macOS and Linux</th></tr><tr><td>Fenvyr Coder 0.5B, 0.4 GB, for slow computers. It makes <a href="https://github.com/Zubair-hussain/FENVYR/blob/main/docs/BENCHMARKS.md">more mistakes</a></td><td><code>~\.fenvyr\app\scripts\setup.ps1 -Small</code></td><td><code>~/.fenvyr/app/scripts/setup.sh --small</code></td></tr><tr><td>Larger model, 4.7 GB, for 16 GB of memory or more. It is slower</td><td><code>~\.fenvyr\app\scripts\setup.ps1 -Large</code></td><td><code>~/.fenvyr/app/scripts/setup.sh --large</code></td></tr><tr><td>Also pictures, videos and chat, 5.3 GB more</td><td><code>~\.fenvyr\app\scripts\setup.ps1 -Create</code></td><td><code>~/.fenvyr/app/scripts/setup.sh --create</code></td></tr></table>

If Windows says that running scripts is disabled, use `powershell -ExecutionPolicy Bypass -File` in front of the script.

Videos and 4K also need [ffmpeg](https://ffmpeg.org) on your PATH: `winget install ffmpeg`, `brew install ffmpeg` or `sudo apt install ffmpeg`.

[Source of this page: docs/INSTALL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/INSTALL.md)
