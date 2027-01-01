# main in engine/src/main.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn main()
```

## Source

```
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(match run(args) { Ok(c) => c, Err(e) => { note!("error: {e:#}"); 2 } });
}
```

[engine/src/main.rs, lines 55 to 58](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs#L55-L58)

## See also

- [engine/src/main.rs](../source/engine-main.md)
