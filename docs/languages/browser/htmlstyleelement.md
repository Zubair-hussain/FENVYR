# HTMLStyleElement

The **`HTMLStyleElement`** interface represents a `<style>` element. It inherits properties and methods from its parent, `HTMLElement`.

In most cases, this interface doesn't allow you to manipulate the CSS it contains. To manipulate CSS, see [Using dynamic styling information](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model/Using_dynamic_styling_information) for an overview of the objects used to manipulate specified CSS properties using the DOM.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLStyleElement.blocking`
  - : A string indicating that certain operations should be blocked on the fetching of critical subresources. It reflects the `blocking` attribute of the `<style>` element.
- `HTMLStyleElement.media`
  - : A string reflecting the HTML attribute representing the intended destination medium for style information.
- `HTMLStyleElement.type` (deprecated)
  - : A string reflecting the HTML attribute representing the type of style being applied by this statement.
- `HTMLStyleElement.disabled`
  - : A boolean value indicating whether or not the associated stylesheet is disabled.
- `HTMLStyleElement.sheet` (read-only)
  - : Returns the `CSSStyleSheet` object associated with the given element, or `null` if there is none.

## Instance methods

_No specific method; inherits methods from its parent, `HTMLElement`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLStyleElement. Licence: CC BY-SA 2.5, code examples CC0.
