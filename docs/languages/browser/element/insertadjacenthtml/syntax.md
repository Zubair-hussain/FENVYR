# Element: insertAdjacentHTML() method: Syntax

```js
insertAdjacentHTML(position, input)
```

### Parameters

- `position`
  - : A string representing the position relative to the element. Must be one of the following strings:
    - `"beforebegin"`
      - : Before the element. Only valid if the element is in the DOM tree and has a parent element.
    - `"afterbegin"`
      - : Just inside the element, before its first child.
    - `"beforeend"`
      - : Just inside the element, after its last child.
    - `"afterend"`
      - : After the element. Only valid if the element is in the DOM tree and has a parent element.
- `input`
  - : A `TrustedHTML` instance or string defining the HTML or XML to be parsed.

### Return value

None (`undefined`).

### Exceptions

This method may raise a `DOMException` of one of the following types:

- `NoModificationAllowedError` `DOMException`
  - : Thrown if `position` is `"beforebegin"` or `"afterend"` and the element either does not have a parent or its parent is the `Document` object.
- `SyntaxError` `DOMException`
  - : Thrown if:
    - `position` is not one of the four listed values.
    - The input is XML that is not well-formed.
- `TypeError`
  - : Thrown if the property is set to a string when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/insertAdjacentHTML. Licence: CC BY-SA 2.5, code examples CC0.
