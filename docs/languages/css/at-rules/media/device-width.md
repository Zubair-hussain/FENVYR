# `device-width` CSS media feature

> [!NOTE]
> To query for the width of the viewport, developers should use the [`width`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/width) media feature instead.

The **`device-width`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) can be used to test the width of an output device's rendering surface.

## Syntax

The `device-width` feature is specified as a `&lt;length&gt;` value. It is a range feature, meaning that you can also use the prefixed **`min-device-width`** and **`max-device-width`** variants to query minimum and maximum values, respectively.

## Examples

### Applying a special stylesheet for devices that are narrower than 800 pixels

```html
<link
  rel="stylesheet"
  media="screen and (max-device-width: 799px)"
  href="https://cdn.example.com/narrow-styles.css" />
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media/device-width. Licence: CC BY-SA 2.5, code examples CC0.
