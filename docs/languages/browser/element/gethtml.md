# Element: getHTML() method

The **`getHTML()`** method of the `Element` interface is used to serialize an element's DOM to an HTML string.

The method provides an options argument that enables the serialization of child nodes that are shadow roots.
The options can be used to include nested shadow roots that have been set as `serializable`, and/or a specified array of `ShadowRoot` objects, which may be either open or closed.

Without arguments, child nodes that are shadow roots are not serialized, and this method behaves in the same way as reading the value of `Element.innerHTML`.

Note that some browsers serialize the `<` and `>` characters as `&lt;` and `&gt;` when they appear in attribute values (see [Browser compatibility](#browser_compatibility)).
This is to prevent a potential security vulnerability ([mutation XSS](https://securitum.com/mutation-xss-via-mathml-mutation-dompurify-2-0-17-bypass.html)) in which an attacker can craft input that bypasses a [sanitization function](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS#sanitization), enabling a cross-site scripting (XSS) attack.

## Syntax

```js
getHTML(options)
```

### Parameters

- `options` (optional)
  - : An options object with the following optional parameters:
    - `serializableShadowRoots`
      - : A boolean value that specifies whether to include `serializable` shadow roots.
        The default value is `false`.
    - `shadowRoots`
      - : An array of `ShadowRoot` objects to serialize.
        These are included regardless of whether they are marked as `serializable`, or if they are open or closed.
        The default value is an empty array.

### Return value

A string that represents the HTML serialization of the element.

### Exceptions

None.

## See Also

- `ShadowRoot.getHTML()`
- `Element.innerHTML`
- `Element.setHTMLUnsafe()`
- `ShadowRoot.setHTMLUnsafe()`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/getHTML. Licence: CC BY-SA 2.5, code examples CC0.
