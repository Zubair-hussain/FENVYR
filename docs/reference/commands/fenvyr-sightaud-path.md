# fenvyr sightaud [PATH]

[Documentation](../README.md) · Terminal commands

Security and quality audit (a plugin).

## Usage

```
fenvyr sightaud [PATH]
```

## Example

```
fenvyr sightaud --format md > audit.md
fenvyr sightaud --format sarif > audit.sarif
fenvyr sightaud --fail-on high
```

## Example

```
fenvyr errors --json
fenvyr fix --all --no-model
fenvyr sightaud --fail-on critical
```

Add `--json` to get the result as data, and `--root DIR` to run it on another folder.
