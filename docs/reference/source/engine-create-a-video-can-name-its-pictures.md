# a_video_can_name_its_pictures in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn a_video_can_name_its_pictures()
```

## Source

```
    fn a_video_can_name_its_pictures() {
        assert_eq!(pictures_in("20s the way home --pictures a.png, b.png"), ("20s the way home", Some("a.png, b.png")));
        assert_eq!(pictures_in("--pictures a.png"), ("my video", Some("a.png")));
        assert_eq!(pictures_in("the way home"), ("the way home", None));
    }
```

[engine/src/create.rs, lines 352 to 356](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L352-L356)

## See also

- [engine/src/create.rs](../source/engine-create.md)
