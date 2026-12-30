# Element: outerHTML property: Value

Getting the property returns a string containing an HTML serialization of the `element` and its descendants.

Setting the property accepts either a `TrustedHTML` object or a string.
The input is parsed as HTML and replaces the element and all its descendants with the result.
When set to the `null` value, that `null` value is converted to the empty string (`""`), so `element.outerHTML = null` is equivalent to `element.outerHTML = ""`.

### Exceptions

- `NoModificationAllowedError` `DOMException`
  - : Thrown if an attempt was made to set `outerHTML` on an element which is a direct child of a `Document`, such as `Document.documentElement`.
- `SyntaxError` `DOMException`
  - : Thrown if an attempt was made to set `outerHTML` using an XML input which is not well-formed.
- `TypeError`
  - : Thrown if the property is set to a string when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/outerHTML. Licence: CC BY-SA 2.5, code examples CC0.
