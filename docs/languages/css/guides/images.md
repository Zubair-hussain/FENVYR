# CSS images

The **CSS images** module defines the types of images that can be used (the `image` type, containing URLs, gradients and other types of images), how to resize them and how they, and other replaced content, interact with the different layout models.

## Reference

### Properties

- `image-orientation`
- `image-rendering`
- `object-fit`
- `object-position`
- `object-view-box`

The CSS images module also defines the `image-resolution` property. Currently, no browsers support this feature.

### Functions

- `linear-gradient()`
- `radial-gradient()`
- `repeating-linear-gradient()`
- `repeating-radial-gradient()`
- `conic-gradient()`
- `repeating-conic-gradient()`
- `cross-fade()`
- `element()`
- `image-set()`

The CSS images module also defines the `image()` function. Currently, no browsers support this feature.

### Data types

- `gradient`
- `image`

## Guides

- [Using CSS gradients](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Images/Using_gradients)
  - : Presents a specific type of CSS images, _gradients_, and how to create and use these.

- [Implementing image sprites in CSS](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Images/Implementing_image_sprites)
  - : Describes the common technique grouping several images in one single document to save download requests and speed up the availability of a page.

- [Styling replaced elements](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Images/Replaced_element_properties)
  - : Introduces the properties that only apply to _replaced elements_.

- [Understanding aspect ratios](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_sizing/Aspect_ratios)
  - : Learn about the `aspect-ratio` property, discuss aspect ratios for replaced and non-replaced elements, and examine some common aspect ratio use cases.

- [Using the CSS `object-view-box` property](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Images/Using_object-view-box)
  - : Learn the CSS `object-view-box` property, including how to zoom in, zoom out, and pan across images.

## Related concepts

- `&lt;url&gt;`
- `url()`
- [`<basic-shape-rect>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/basic-shape#syntax_for_rectangles_basic-shape-rect)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Images. Licence: CC BY-SA 2.5, code examples CC0.
