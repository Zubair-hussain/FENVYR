# CSS Custom Highlight API: Interfaces

- `Highlight`
  - : This interface is used to represent a collection of ranges to be styled on a document.
- `HighlightRegistry`
  - : Accessible via `CSS.highlights`, this `Map`-like object is used to register highlights with custom identifiers.

### Related interfaces

- `AbstractRange`
  - : The base interface for different types of ranges. A `Highlight` can contain any type of range.
- `StaticRange`
  - : A fixed range: its start and end stay the same, even if the DOM changes. Use it for highlights if the DOM won't change or if your code replaces the ranges after each change.
- `Range`
  - : A range that the browser updates as the DOM changes, so that it stays matched to the content. Use it for highlights that must follow content as it changes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSS_Custom_Highlight_API. Licence: CC BY-SA 2.5, code examples CC0.
