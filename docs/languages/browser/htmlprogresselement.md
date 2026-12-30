# HTMLProgressElement

The **`HTMLProgressElement`** interface provides special properties and methods (beyond the regular `HTMLElement` interface it also has available to it by inheritance) for manipulating the layout and presentation of `<progress>` elements.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLProgressElement.max`
  - : A `double` value reflecting the content attribute of the same name, limited to numbers greater than zero. Its default value is `1.0`.
- `HTMLProgressElement.position` (read-only)
  - : Returns a `double` value returning the result of dividing the current value (`value`) by the maximum value (`max`); if the progress bar is an indeterminate progress bar, it returns `-1`.
- `HTMLProgressElement.value`
  - : A `double` value that reflects the current value; if the progress bar is an indeterminate progress bar, it returns `0`.
- `HTMLProgressElement.labels` (read-only)
  - : Returns `NodeList` containing the list of `<label>` elements that are labels for this element.

## Instance methods

_No specific method; inherits methods from its parent, `HTMLElement`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLProgressElement. Licence: CC BY-SA 2.5, code examples CC0.
