# HTMLEmbedElement

The **`HTMLEmbedElement`** interface provides special properties (beyond the regular `HTMLElement` interface it also has available to it by inheritance) for manipulating `<embed>` elements.

> [!NOTE]
> This topic describes the `HTMLEmbedElement` interface as defined in the standard. It does not address earlier, non-standardized version of the interface.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLEmbedElement.align` (deprecated)
  - : A string representing an enumerated property indicating alignment of the element's contents with respect to the surrounding context. The possible values are `"left"`, `"right"`, `"center"`, and `"justify"`.
- `HTMLEmbedElement.height`
  - : A string reflecting the [`height`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/embed#height) HTML attribute, containing the displayed height of the resource.
- `HTMLEmbedElement.name` (deprecated)
  - : A string representing the name of the embedded object.
- `HTMLEmbedElement.src`
  - : A string that reflects the [`src`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/embed#src) HTML attribute, containing the address of the resource.
- `HTMLEmbedElement.type`
  - : A string that reflects the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/embed#type) HTML attribute, containing the type of the resource.
- `HTMLEmbedElement.width`
  - : A string that reflects the [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/embed#width) HTML attribute, containing the displayed width of the resource.

## Instance methods

_Also inherits methods from its parent interface, `HTMLElement`._

- `HTMLEmbedElement.getSVGDocument()`
  - : Returns the embedded SVG as a `Document`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLEmbedElement. Licence: CC BY-SA 2.5, code examples CC0.
