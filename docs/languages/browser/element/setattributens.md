# Element: setAttributeNS() method

> [!WARNING]
> This method can take attribute values that are parsed as HTML, a script, or as a script URL, depending on the attribute.
> APIs like this are known as [injection sinks](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#concepts_and_usage), and are potentially a vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, if the value originally came from an attacker.
>
> You can mitigate this risk by always passing the appropriate trusted type object (`TrustedHTML`, `TrustedScript`, or `TrustedScriptURL`) instead of strings for those attributes that require them, and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types).
> See [Security considerations](https://developer.mozilla.org/en-US/docs/Web/API/Element/setAttribute#security_considerations) in `Element.setAttribute()` for more information.

The **`setAttributeNS()`** method of the `Element` interface adds a new attribute or changes the value of an attribute with the given namespace and name.

If you are working with HTML documents and you don't need to specify the requested attribute as being part of a specific namespace, use the `setAttribute()` method instead.

## Syntax

```js
setAttributeNS(namespaceURI, qualifiedName, value)
```

### Parameters

- `namespaceURI`
  - : A string specifying the namespace of the attribute to set, or the empty string.

- `qualifiedName`
  - : A string identifying the attribute by its qualified name, which has the format `prefix:localName` or `localName`, where the parts are defined as:
    - `prefix`
      - : A "short alias" for the namespace.
        The prefix is optional, but if it is specified the `namespaceURI` parameter must also be specified.
        If the prefix is set to `xml` or `xmlns`, the `namespaceURI` must be set to `http://www.w3.org/XML/1998/namespace` or `http://www.w3.org/2000/xmlns/`, respectively.

    - `localName`
      - : The local name of the attribute.

- `value`
  - : A trusted type or string containing the value to assign to the attribute.

    Trusted type instances must be passed for the following attributes when trusted types are enforced:
    - Event handler content attributes, such as `onclick` and `onload`, require a `TrustedScript`.
    - `HTMLIFrameElement.srcdoc` require a `TrustedHTML` instance.
    - `HTMLScriptElement.src` require a `TrustedScriptURL` instance.
    - `SVGScriptElement.href` require a `TrustedScriptURL` instance.

    Trusted types are not enforced for other attributes, so a string or any trusted type may be passed.

### Return value

None (`undefined`).

### Exceptions

- `NamespaceError` `DOMException`
  - : Thrown if the [`namespaceURI`](#namespaceuri) value is:
    - not a valid namespace URI.
    - set to the empty string when `prefix` has a value.
    - not the value `http://www.w3.org/XML/1998/namespace` or `http://www.w3.org/2000/xmlns/` when [`prefix`](#prefix) is set to `xml` or `xmlns`, respectively.
- `InvalidCharacterError` `DOMException`
  - : Thrown if either the [`prefix`](#prefix) or [`localName`](#localname) is not valid:
    - The `prefix` must have at least one character, and cannot contain ASCII whitespace, `NULL`, `/`, or `>` (U+0000, U+002F, or U+003E, respectively).
    - The `localName` must have at least one character, and may not contain ASCII whitespace, `NULL`, `/`, `=` or `>` (U+0000, U+002F, U+003D, or U+003E, respectively).

    > [!NOTE]
    > Earlier versions of the specification were more restrictive, requiring that the `qualifiedName` be a valid [XML name](https://www.w3.org/TR/xml/#dt-name).

- `TypeError`
  - : Thrown if [`value`](#value) is passed a string instead of a trusted type object (for those attributes that require them) when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.

## Examples

### Basic usage

```js
let d = document.getElementById("d1");
d.setAttributeNS(
  "http://www.mozilla.org/ns/specialspace",
  "spec:align",
  "center",
);
```

### Trusted types

The [Setting unsafe attributes](https://developer.mozilla.org/en-US/docs/Web/API/Element/setAttribute#setting_unsafe_attributes) example in `setAttribute()` shows how you might use `setAttributeNS()` with the [trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setAttributeNS. Licence: CC BY-SA 2.5, code examples CC0.
