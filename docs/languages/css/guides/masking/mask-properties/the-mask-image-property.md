# CSS mask properties: The mask-image property

The minimum requirement to create a mask is a `mask-image` property set to a value other than `none`.
The keyword `none` within a list of mask sources creates a mask layer. However, if `none` is the only value of the `mask-image` property, no masking occurs.

The mask image can be a [CSS gradient](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Images/Using_gradients), an [imported image](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Masking/Introduction#with_imported_images) (such as a PNG, SVG, etc.), or an SVG `<mask>` element.

In this example, we create five mask layers, including an imported image, two gradients, a layer with no image, and an SVG `<mask>` source as the mask image.

```css
.masked-element {
  mask-image:
    url("alphaImage.png"), linear-gradient(to right, black, transparent),
    radial-gradient(circle, white 50%, transparent 75%), none, url("#svg-mask");
}
```

Because one of the mask images is specified as `none`, only four mask images are applied to the `.masked-element` element, while creating five mask layers.

### The importance of `none`

The `none` layer generally has no visual effect (see the [`mask-composite` property](#the_mask-composite_property) for how it impacts the applied mask), but as each value in a comma-separated list of `mask-*` values applies to a separate mask layer, the `none` value serves an important purpose even when it doesn't change the composited mask.

This fourth layer in our five-layer structure will match the fourth value of any other comma-separated `mask-*` property values. As previously mentioned, the number of layers is determined by the number of comma-separated values in the `mask-image` property value, even if a value is `none`. Each `mask-*` value is matched up with the `mask-image` values, in order. If the number of values in a `mask-*` property differs from the number of mask layers, any excess values are ignored, or, if the property has fewer values than the number of mask layers, the values are repeated.

If a `mask-*` property has a single value, this value applies to all the layers. If we have five values, the fourth value applies to the `none` layer, with the last value being applied to the `<mask>` source layer. If there are two comma-separated values, the first value will apply to all the odd layers only, including that `<mask>` source layer. For example, each `mask-*` property may have a different number of values:

```css
.masked-element {
  mask-image:
    url("alphaImage.png"), linear-gradient(to right, black, transparent),
    radial-gradient(circle, white 50%, transparent 75%), none, url("#svg-mask");
  mask-repeat: repeat-x, repeat-y;
  mask-position:
    center,
    top left,
    bottom right;
}
```

In this case, every odd layer will be repeated along the x-axis while every even layer is repeated along the y-axis. The first and fourth layer images will be centered, while the second and fifth will be positioned in the top left corner. The `none` means the fifth layer's `#svg-mask` image will be repeated along the x-axis starting at the top left corner.

Learn more about [mask layers and the `none` keyword](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Masking/Multiple_masks#mask_layers_and_the_none_keyword).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Masking/Mask_properties. Licence: CC BY-SA 2.5, code examples CC0.
