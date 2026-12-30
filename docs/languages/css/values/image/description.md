# `<image>` CSS type: Description

CSS can handle the following kinds of images:

- Images with _intrinsic dimensions_ (a natural size), like a JPEG, PNG, or other [raster format](https://en.wikipedia.org/wiki/Raster_graphics).
- Images with _multiple intrinsic dimensions_, existing in multiple versions inside a single file, like some .ico formats. (In this case, the intrinsic dimensions will be those of the image largest in area and the aspect ratio most similar to the containing box.)
- Images with no intrinsic dimensions but with _an intrinsic aspect ratio_ between its width and height, like an SVG or other [vector format](https://en.wikipedia.org/wiki/Vector_graphics).
- Images with _neither intrinsic dimensions, nor an intrinsic aspect ratio_, like a CSS gradient.

### Concrete size

CSS determines an object's _concrete size_ using (1) its _intrinsic dimensions_; (2) its _specified size_, defined by CSS properties like `width`, `height`, or `background-size`; and (3) its _default size_, determined by the kind of property the image is used with:

| Kind of Object (CSS Property)                                                                | Default object size                                                                                           |
| -------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `background-image`                                                              | The size of the element's background positioning area                                                         |
| `list-style-image`                                                              | The size of a `1em` character                                                                                 |
| `border-image-source`                                                           | The size of the element's border image area                                                                   |
| `cursor`                                                                        | The browser-defined size matching the usual cursor size on the client's system                                |
| `mask-image`                                                                    | ?                                                                                                             |
| `shape-outside`                                                                 | ?                                                                                                             |
| `mask-border-source`                                                            | ?                                                                                                             |
| `symbols()` for @counter-style                                                  | At risk feature. If supported, the browser-defined size matching the usual cursor size on the client's system |
| `content` for a pseudo-element (`::after`/`::before`) | A 300px × 150px rectangle                                                                                     |

The concrete object size is calculated using the following algorithm:

- If the specified size defines _both the width and the height_, these values are used as the concrete object size.
- If the specified size defines _only the width or only the height_, the missing value is determined using the intrinsic ratio, if there is any, the intrinsic dimensions if the specified value matches, or the default object size for that missing value.
- If the specified size defines _neither the width nor the height_, the concrete object size is calculated so that it matches the intrinsic aspect ratio of the image but without exceeding the default object size in any dimension. If the image has no intrinsic aspect ratio, the intrinsic aspect ratio of the object it applies to is used; if this object has none, the missing width or height are taken from the default object size.

> [!NOTE]
> Not all browsers support every type of image on every property. See the [browser compatibility section](#browser_compatibility) for details.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/image. Licence: CC BY-SA 2.5, code examples CC0.
