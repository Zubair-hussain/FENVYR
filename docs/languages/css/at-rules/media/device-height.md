# `device-height` CSS media feature

> [!NOTE]
> To query for the height of the viewport, developers should use the [`height`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/height) media feature instead.

The **`device-height`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) can be used to test the height of an output device's rendering surface.

## Syntax

The `device-height` feature is specified as a `&lt;length&gt;` value. It is a range feature, meaning that you can also use the prefixed **`min-device-height`** and **`max-device-height`** variants to query minimum and maximum values, respectively.

## Examples

### Applying a special stylesheet for devices that are shorter than 800 pixels

```html
<link
  rel="stylesheet"
  media="screen and (max-device-height: 799px)"
  href="https://cdn.example.com/short-styles.css" />
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media/device-height. Licence: CC BY-SA 2.5, code examples CC0.
