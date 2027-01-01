# Use it in scripts

[Documentation](../README.md) · Tutorial

Every command works without the interface, and `--json` gives output that other programs can read. Exit codes: `0` is fine, `1` means errors were found or left, `2` means the command could not run.

```
fenvyr errors --json
fenvyr fix --all --no-model
fenvyr sightaud --fail-on critical
```

[Source of this page: docs/TUTORIAL.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TUTORIAL.md)
