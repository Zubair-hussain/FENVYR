# FENVYR_NO_UPDATE setting

[Documentation](../README.md) · Settings

Set to 1 so that Fenvyr does not look for new versions.

## Windows, in PowerShell

```
$env:FENVYR_NO_UPDATE = "value"
```

## macOS and Linux

```
export FENVYR_NO_UPDATE=value
```

Read in [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go).
