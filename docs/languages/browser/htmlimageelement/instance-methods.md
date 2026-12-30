# HTMLImageElement: Instance methods

_Inherits methods from its parent, `HTMLElement`._

- `HTMLImageElement.decode()`
  - : Returns a `Promise` that resolves when the image is decoded and it's safe to append the image to the DOM. This prevents rendering of the next frame from having to pause to decode the image, as would happen if an undecoded image were added to the DOM.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLImageElement. Licence: CC BY-SA 2.5, code examples CC0.
