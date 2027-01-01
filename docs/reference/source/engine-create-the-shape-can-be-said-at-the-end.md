# the_shape_can_be_said_at_the_end in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn the_shape_can_be_said_at_the_end()
```

## Source

```
    fn the_shape_can_be_said_at_the_end() {
        for (t, want) in [("a lighthouse, tall", "tall"), ("a cat, 4k, square", "square"), ("a cat, Wide, 4K", "wide"), ("a tall tree", ""), ("a tall, square tower at night", "")] { assert_eq!(shape_in(t), want, "{t}"); }
    }
```

[engine/src/create.rs, lines 330 to 332](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L330-L332)

## See also

- [engine/src/create.rs](../source/engine-create.md)
