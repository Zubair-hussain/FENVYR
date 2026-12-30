# `<picture>` HTML picture element: Examples

These examples demonstrate how different attributes of the `<source>` element change the selection of the image inside `<picture>`.

### The media attribute

The `media` attribute specifies a media condition (similar to a media query) that the user agent will evaluate for each `<source>` element.

If the `<source>`'s media condition evaluates to `false`, the browser skips it and evaluates the next element inside `<picture>`.

```html
<picture>
  <source srcset="mdn-logo-wide.png" media="(width >= 600px)" />
  <img src="mdn-logo-narrow.png" alt="MDN" />
</picture>
```

You can swap image assets for light and dark themes using the `@media/prefers-color-scheme` media feature:

```html
<picture>
  <source srcset="logo-dark.png" media="(prefers-color-scheme: dark)" />
  <source srcset="logo-light.png" media="(prefers-color-scheme: light)" />
  <img src="logo-light.png" alt="Product logo" />
</picture>
```

### The srcset attribute

The [srcset](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#srcset) attribute is used to offer a list of possible images based on size or the display's pixel density.

It is composed of a comma-separated list of image descriptors. Each image descriptor is composed of a URL of the image, and _either_:

- a _width descriptor_, followed by a `w` (such as `300w`);
  _OR_
- a _pixel density descriptor_, followed by an `x` (such as `2x`) to serve a high-res image for high-DPI screens.

Make sure to note that:

- width and pixel density descriptors should not be used together
- a missing pixel density descriptor implies 1x
- duplicate descriptor values are not allowed (2x & 2x, 100w & 100w)

The following example illustrates the usage of `srcset` attribute with the `<source>` element to specify a high-density and standard-resolution image:

```html
<picture>
  <source srcset="logo.png, logo-1.5x.png 1.5x" />
  <img src="logo.png" alt="MDN Web Docs logo" height="320" width="320" />
</picture>
```

The `srcset` attribute can also be used on the `<img>` element without needing the `<picture>` element. The following example demonstrates how to use the `srcset` attribute to specify standard-resolution and high-density images, respectively:

```html
<img
  srcset="logo.png, logo-2x.png 2x"
  src="logo.png"
  height="320"
  width="320"
  alt="MDN Web Docs logo" />
```

### The sizes attribute

The [`sizes`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#sizes) attribute of the `<source>` element allows you to specify a set of media condition-length pairs and indicate the image display size for each condition. This helps the browser select the most appropriate image from the `srcset` attribute, which lists images with their [intrinsic](https://developer.mozilla.org/en-US/docs/Glossary/Intrinsic_Size) widths.

The browser evaluates the media conditions in the sizes attribute before it downloads any images. See the sizes attribute of the [`<img>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#sizes) and [`<source>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#sizes) elements for more information.

For example:

```html
<picture>
  <source
    srcset="small.jpg 480w, medium.jpg 800w, large.jpg 1200w"
    sizes="(max-width: 600px) 400px, 800px"
    type="image/jpeg" />
  <img src="fallback.jpg" alt="Example image" />
</picture>
```

In this example:

- If the viewport is 600px wide or less, the slot size is 400px; otherwise, it is 800px.
- The browser multiplies the slot size by the device pixel ratio to determine the ideal image width, then picks the closest available image from `srcset`.

Without sizes, the browser will use the default size of the image as specified by its dimensions in pixels. This may not be the best fit for all devices, especially if the image is displayed on different screen sizes or in different contexts.

Please note that sizes will have its effect only if width dimension descriptors are provided with srcset instead of pixel ratio values (200w instead of 2x for example).
For more information on using `srcset`, see the [Responsive images](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Responsive_images) documentation.

### The type attribute

The `type` attribute specifies a [MIME type](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types) for the resource URL(s) in the `<source>` element's `srcset` attribute. If the user agent does not support the given type, the `<source>` element is skipped.

```html
<picture>
  <source srcset="photo.avif" type="image/avif" />
  <source srcset="photo.webp" type="image/webp" />
  <img src="photo.jpg" alt="photo" />
</picture>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/picture. Licence: CC BY-SA 2.5, code examples CC0.
