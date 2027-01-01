# settle in engine/src/create.rs

[Documentation](../README.md) · Source reference

Gives the driver time to free the memory of one model before the next one asks for it. Changing at once has crashed an old driver.

## Signature

```
pub fn settle()
```

## Source

```
pub fn settle() { std::thread::sleep(Duration::from_secs(3)); }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/create.rs, lines 185 to 185](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L185-L185)

## See also

- [engine/src/create.rs](../source/engine-create.md)
