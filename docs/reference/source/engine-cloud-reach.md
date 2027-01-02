# reach in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

The service has several addresses, and some networks block one of them. curl stays with the first, so the others are tried here. Only when nothing was sent yet: a question is never asked twice.

## Signature

```
fn reach<T>(&self, mut one: impl FnMut(&str) -> Result<T, Failed>) -> Result<T, Failed>
```

## Source

```
    fn reach<T>(&self, mut one: impl FnMut(&str) -> Result<T, Failed>) -> Result<T, Failed> {
        static GOOD: Mutex<String> = Mutex::new(String::new());
        let first = GOOD.lock().unwrap().clone();
        let mut last = match one(&first) { Err(Failed::Unreached(e)) => e, r => return r };
        for way in std::iter::once(String::new()).chain(self.ways()).filter(|w| *w != first) {
            match one(&way) { Err(Failed::Unreached(e)) => last = e, r => { *GOOD.lock().unwrap() = way; return r; } }
        }
        Err(Failed::Unreached(last))
    }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)

[engine/src/cloud.rs, lines 107 to 115](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L107-L115)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
