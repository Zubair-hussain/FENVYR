# HTMLParamElement

The **`HTMLParamElement`** interface provides special properties (beyond those of the regular `HTMLElement` object interface it inherits) for manipulating `<param>` elements, representing a pair of a key and a value that acts as a parameter for an `<object>` element.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLParamElement.name` (deprecated)
  - : A string representing the name of the parameter. It reflects the [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/param#name) attribute.
- `HTMLParamElement.value` (deprecated)
  - : A string representing the value associated to the parameter. It reflects the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/param#value) attribute.
- `HTMLParamElement.type` (deprecated)
  - : A string containing the type of the parameter when `valueType` has the `"ref"` value. It reflects the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/param#type) attribute.
- `HTMLParamElement.valueType` (deprecated)
  - : A string containing the type of the `value`. It reflects the [valuetype](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/param#valuetype) attribute and has one of the values: `"data"`, `"ref"`, or `"object"`.

## Instance methods

_No specific methods, inherits methods from its parent, `HTMLElement`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLParamElement. Licence: CC BY-SA 2.5, code examples CC0.
