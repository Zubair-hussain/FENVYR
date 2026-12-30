# Element: setAttribute() method: Syntax

```js
setAttribute(qualifiedName, value)
```

### Parameters

- `qualifiedName`
  - : A string containing the qualified name of the attribute whose value is to be set.
    The attribute name is automatically converted to all lower-case when `setAttribute()` is called on an HTML element in an HTML document.

    The format of the qualified name is `prefix:localName` or `localName`, where the parts are defined as:
    - `prefix` (optional)
      - : A "short alias" for the namespace, as returned by the `prefix` property.
    - `localName`
      - : The local name of the attribute, as returned by the `localName` property.

- `value`
  - : A trusted type or string containing the value to assign to the attribute.

    Trusted type instances must be passed for the following attributes when trusted types are enforced:
    - Event handler content attributes, such as `onclick` and `onload`, require a `TrustedScript`.
    - `HTMLIFrameElement.srcdoc` require a `TrustedHTML` instance.
    - `HTMLScriptElement.src` require a `TrustedScriptURL` instance.
    - `SVGScriptElement.href` require a `TrustedScriptURL` instance.

    Trusted types are not enforced for other attributes, so a string or any trusted type may be passed.

    A specified non-string value specified is converted automatically into a string.

    Boolean attributes are considered to be `true` if they're present on the element at all.
    You should set `value` to the empty string (`""`) or the attribute's name, with no leading or trailing whitespace.
    See the [example](#examples) below for a practical demonstration.

### Return value

None (`undefined`).

### Exceptions

- `InvalidCharacterError` `DOMException`
  - : Thrown if either the [`prefix`](#prefix) or [`localName`](#localname) is not valid:
    - The `prefix` must have at least one character, and cannot contain ASCII whitespace, `NULL`, `/`, or `>` (U+0000, U+002F, or U+003E, respectively).
    - The `localName` must have at least one character, and may not contain ASCII whitespace, `NULL`, `/`, `=` or `>` (U+0000, U+002F, U+003D, or U+003E, respectively).

    > [!NOTE]
    > Earlier versions of the specification were more restrictive, requiring that the `qualifiedName` be a valid [XML name](https://www.w3.org/TR/xml/#dt-name).

- `TypeError`
  - : Thrown if [`value`](#value) is passed a string instead of a trusted type object (for those attributes that require them) when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setAttribute. Licence: CC BY-SA 2.5, code examples CC0.
