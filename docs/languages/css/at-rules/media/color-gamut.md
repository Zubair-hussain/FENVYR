# `color-gamut` CSS media feature

The **`color-gamut`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) is used to apply CSS styles based on the approximate range of color gamut supported by the user agent and the output device.

## Syntax

The `color-gamut` feature is specified as one of the following color spaces as keyword values:

- `srgb`
  - : The user agent and the output device can support approximately the [sRGB](https://developer.mozilla.org/en-US/docs/Glossary/Color_space#srgb) gamut or more. This includes the vast majority of color displays.
- `p3`
  - : The user agent and the output device can support approximately the gamut specified by the [Display P3](https://registry.color.org/rgb-registry/displayp3) color space or more. The P3 gamut is larger than and includes the sRGB gamut.
- `rec2020`
  - : The user agent and the output device can support approximately the gamut specified by the [ITU-R Recommendation BT.2020](https://en.wikipedia.org/wiki/Rec._2020) color space or more. The REC. 2020 gamut is larger than and includes the P3 gamut.

## Examples

### HTML

```html
<p>This is a test.</p>
```

### CSS

```css
p {
  padding: 10px;
  border: solid;
}

@media (color-gamut: srgb) {
  p {
    background: #f4ae8a;
  }
}
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media/color-gamut. Licence: CC BY-SA 2.5, code examples CC0.
