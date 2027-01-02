# a_reset_graphics_card_is_recognised in engine/src/create.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn a_reset_graphics_card_is_recognised()
```

## Source

```
    fn a_reset_graphics_card_is_recognised() {
        assert!(card_stopped("sd-cli failed: [E] flux graph execution failed on Vulkan1: vk::Device::waitSemaphores: ErrorDeviceLost"));
        assert!(card_stopped("sd-cli failed: [E] Vulkan1 scheduler cleanup failed: resource deadlock would occur"));
        assert!(card_stopped("sd-cli failed: [E] generate failed: line 59, column 14: diffusion compute failed"));
        assert!(!card_stopped("sd-cli failed: cannot open the file x.png"));
        assert!(!card_stopped("stopped"));
    }
```

[engine/src/create.rs, lines 343 to 349](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L343-L349)

## See also

- [engine/src/create.rs](../source/engine-create.md)
