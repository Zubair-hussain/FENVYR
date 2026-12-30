# Element: beforeHTMLUnsafe() method

> This is experimental.

> [!WARNING]
> This method parses its input as HTML, writing the result into the DOM.
> APIs like this are known as [injection sinks](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#concepts_and_usage), and are potentially a vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, if the input originally came from an attacker.
>
> You can mitigate this risk by always passing `TrustedHTML` objects instead of strings and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types).
> See [Security considerations of the unsafe methods](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#security_considerations_of_the_unsafe_methods) for more information.

> [!NOTE]
> `Element.beforeHTML()` should almost always be used (where supported) instead of this method as it is always [XSS-safe](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods).

The **`beforeHTMLUnsafe()`** method of the `Element` interface is used to parse HTML input into a `DocumentFragment` and insert it in the children list of the `Element`'s parent, just before the element. The method may optionally [sanitize](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) the input while parsing it.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/beforeHTMLUnsafe. Licence: CC BY-SA 2.5, code examples CC0.
