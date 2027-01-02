# camera in engine/src/create.rs

[Documentation](../README.md) · Source reference

The camera slowly moves in, out, left or right, a different way each time.

## Signature

```
fn camera(i: usize, frames: u32) -> String
```

## Source

```
fn camera(i: usize, frames: u32) -> String {
    let p = format!("(1-cos(PI*on/{frames}))/2");
    let (z, x, y) = match i % 4 {
        0 => (format!("1+0.14*{p}"), "(iw-iw/zoom)/2".to_string(), "(ih-ih/zoom)/2".to_string()),
        1 => ("1.14".into(), format!("(iw-iw/zoom)*{p}"), "(ih-ih/zoom)/2".into()),
        2 => (format!("1.14-0.14*{p}"), "(iw-iw/zoom)/2".into(), "(ih-ih/zoom)/2".into()),
        _ => ("1.14".into(), format!("(iw-iw/zoom)*(1-{p})"), "(ih-ih/zoom)/3".into()),
    };
    format!("zoompan=z='{z}':x='{x}':y='{y}':d={frames}")
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)

[engine/src/create.rs, lines 226 to 235](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L226-L235)

## See also

- [engine/src/create.rs](../source/engine-create.md)
