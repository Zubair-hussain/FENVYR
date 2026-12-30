# Declaring multiple masks: Order of shorthand component properties

For the most part, the order of the properties is flexible, but there are a few quirks and exceptions.

### Ordering rules for `mask-origin` and `mask-clip`

The `mask-origin` value, listed in the syntax as `<origin>`, comes before the `mask-clip` values, listed in the syntax as `<clip>`.

`<image> <position> / <size> <repeat> <origin> <clip> <composite> <mode>`

Both accept [`<geometry-box>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/box-edge#geometry-box) keywords. In addition, `mask-clip` also accepts `no-clip`. Because of this, the order of these two matters when you want to set `mask-clip` to any value other than `no-clip`.

- If one `<geometry-box>` value is present along with the `no-clip` keyword, then the `<geometry-box>` sets the `mask-origin` value, and `mask-clip` is set to `no-clip`. In this case, the order doesn't matter.

- If only one `<geometry-box>` value is present and there is no `no-clip` keyword, both the `mask-origin` and `mask-clip` components are set to that value. As there is only one value, again the ordering doesn't matter.

- If two `<geometry-box>` values are present, the first sets the `mask-origin` component and the second sets the `mask-clip` component. In this case, the order is very important.

Setting the incorrect order for the `mask-origin` and `mask-clip` values may affect the appearance, but will not cause the declaration to fail.

### Ordering rules for `mask-size` and `mask-position`

You may have noticed a slash between `mask-position` and `mask-size`, listed in the syntax as `<position>` and `<size>`. Both properties accept similar values.

`<image> <position> / <size> <repeat> <origin> <clip> <composite> <mode>`

In this case, the order is very important. If only one or a pair of `length-percentage` values are present, it will define the position of the image rather than the size. Including both a position and a size in a mask layer without including the slash between the two will invalidate the entire declaration.

```css
mask:
  url("star.svg") bottom 2em right 4em / auto 2vw no-repeat padding-box
    content-box luminance,
  url("circle.svg") 100px 100px / 50% repeat-x border-box padding-box alpha;
```

If a single pair of `<length-percentage>` values is present, it sets the `mask-position` property, and the `mask-size` will be `auto`. If a layer includes both a `mask-size` and a `mask-position`, the `mask-size` property value must come after the `mask-position` property value and the values must be separated by a forward slash (`/`). The slash is required even if the `mask-size` is set to a value that is not a valid `mask-position` value.

```css
mask: url("star.svg") contain;
mask: url("star.svg") 10px 10px cover;
mask: url("star.svg") top right 100px 100px;
```

```css
mask: url("star.svg") 10px 10px / cover;
mask: url("star.svg") top 100px right 100px;
mask: url("star.svg") top right / 100px 100px;
```

To include a `mask-size` in a mask layer using the `mask` shorthand, you must include a `mask-position` value with a slash immediately before it.

> [!WARNING]
> If you include a size in a mask layer but forget the slash after the position, the entire declaration will become invalid.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Masking/Multiple_masks. Licence: CC BY-SA 2.5, code examples CC0.
