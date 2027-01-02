# Install it

[Documentation](../README.md) · Install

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

[Source of this page: docs/INSTALL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/INSTALL.md)
