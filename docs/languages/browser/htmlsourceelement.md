# HTMLSourceElement

The **`HTMLSourceElement`** interface provides special properties (beyond the regular `HTMLElement` object interface it also has available to it by inheritance) for manipulating `<source>` elements.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLSourceElement.height`
  - : A number that reflects the [`height`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#height) HTML attribute, indicating the height of the image resource in CSS pixels. The property has a meaning only if the parent of the current `<source>` element is a `<picture>` element.
- `HTMLSourceElement.media`
  - : A string reflecting the [`media`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#media) HTML attribute, containing the intended type of the media resource.
- `HTMLSourceElement.sizes`
  - : A string representing image sizes between breakpoints
- `HTMLSourceElement.src`
  - : A string reflecting the [`src`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#src) HTML attribute, containing the URL for the media resource. The `HTMLSourceElement.src` property has a meaning only when the associated `<source>` element is nested in a media element that is a `<video>` or an `<audio>` element. It has no meaning and is ignored when it is nested in a `<picture>` element.

    > [!NOTE]
    > If the `src` property is updated (along with any siblings), the parent `HTMLMediaElement`'s `load` method should be called when done, since `<source>` elements are not re-scanned automatically.

- `HTMLSourceElement.srcset`
  - : A string reflecting the [`srcset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#srcset) HTML attribute, containing a list of candidate images, separated by a comma (`',', U+002C COMMA`). A candidate image is a URL followed by a `'w'` with the width of the images, or an `'x'` followed by the pixel density.
- `HTMLSourceElement.type`
  - : A string reflecting the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#type) HTML attribute, containing the type of the media resource.
- `HTMLSourceElement.width`
  - : A number that reflects the [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/source#width) HTML attribute, indicating the width of the image resource in CSS pixels. The property has a meaning only if the parent of the current `<source>` element is a `<picture>` element.

## Instance methods

_No specific method; inherits methods from its parent, `HTMLElement`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLSourceElement. Licence: CC BY-SA 2.5, code examples CC0.
