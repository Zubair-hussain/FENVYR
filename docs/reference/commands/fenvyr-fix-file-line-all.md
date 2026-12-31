# fenvyr fix FILE:LINE | --all

[Documentation](../README.md) · Terminal commands

Fix errors; each change is checked and can be undone.

## Usage

```
fenvyr fix FILE:LINE | --all
```

## Example

```
fenvyr errors --json
fenvyr fix --all --no-model
fenvyr sightaud --fail-on critical
```

Add `--json` to get the result as data, and `--root DIR` to run it on another folder.
