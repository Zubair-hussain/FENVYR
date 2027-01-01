# FENVYR_GPU_LAYERS setting

[Documentation](../README.md) · Settings

How much of a text model goes to the graphics card. 0 uses only the processor.

## Windows, in PowerShell

```
$env:FENVYR_GPU_LAYERS = "value"
```

## macOS and Linux

```
export FENVYR_GPU_LAYERS=value
```

Read in [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs).
