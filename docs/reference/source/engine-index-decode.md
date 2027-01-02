# decode in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn decode(b: &[u8]) -> impl Iterator<Item = (u32, u16)> + '_
```

## Source

```
fn decode(b: &[u8]) -> impl Iterator<Item = (u32, u16)> + '_ {
    let (mut i, mut id) = (0, 0u32);
    std::iter::from_fn(move || { id = id.wrapping_add(get(b, &mut i)?); Some((id, get(b, &mut i)? as u16)) })
}
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)

[engine/src/index.rs, lines 121 to 124](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L121-L124)

## See also

- [engine/src/index.rs](../source/engine-index.md)
