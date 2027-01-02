# Updates

[Documentation](../README.md) · Install

Fenvyr looks for a new version when it starts and every 15 to 30 minutes while it is open, and asks you before it installs one. In the window, click **Update now**: it checks the download against its hash, starts again and opens the chat you were in. In the terminal, type `/update`. Without the interface, run `fenvyr update`. To look, it asks GitHub for the number of the newest release. `FENVYR_NO_UPDATE=1` switches that off. Version 0.1.2 and older do not have this yet, so run the install line once more there. A copy you built yourself is never replaced.

<table><tr><th>Option</th><th>Windows</th><th>macOS and Linux</th></tr><tr><td>Fenvyr Coder 0.5B, 0.4 GB, for slow computers. It makes <a href="https://github.com/Zubair-hussain/FENVYR/blob/main/docs/BENCHMARKS.md">more mistakes</a></td><td><code>~\.fenvyr\app\scripts\setup.ps1 -Small</code></td><td><code>~/.fenvyr/app/scripts/setup.sh --small</code></td></tr><tr><td>Larger model, 4.7 GB, for 16 GB of memory or more. It is slower</td><td><code>~\.fenvyr\app\scripts\setup.ps1 -Large</code></td><td><code>~/.fenvyr/app/scripts/setup.sh --large</code></td></tr><tr><td>Also pictures, videos and chat, 5.3 GB more</td><td><code>~\.fenvyr\app\scripts\setup.ps1 -Create</code></td><td><code>~/.fenvyr/app/scripts/setup.sh --create</code></td></tr></table>

If Windows says that running scripts is disabled, use `powershell -ExecutionPolicy Bypass -File` in front of the script.

Videos and 4K also need [ffmpeg](https://ffmpeg.org) on your PATH: `winget install ffmpeg`, `brew install ffmpeg` or `sudo apt install ffmpeg`.

[Source of this page: docs/INSTALL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/INSTALL.md)
