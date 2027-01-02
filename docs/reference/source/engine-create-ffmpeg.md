# ffmpeg in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn ffmpeg() -> Result<PathBuf>
```

## Source

```
fn ffmpeg() -> Result<PathBuf> { which("ffmpeg").context("videos and 4K need ffmpeg, which is not installed. Get it from https://ffmpeg.org") }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)

[engine/src/create.rs, lines 217 to 217](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L217-L217)

## See also

- [engine/src/create.rs](../source/engine-create.md)
