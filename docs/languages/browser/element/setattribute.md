# Element: setAttribute() method

> [!WARNING]
> This method can take attribute values that are parsed as HTML, a script, or as a script URL, depending on the attribute.
> APIs like this are known as [injection sinks](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#concepts_and_usage), and are potentially a vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, if the value originally came from an attacker.
>
> You can mitigate this risk by always passing the appropriate trusted type object (`TrustedHTML`, `TrustedScript`, or `TrustedScriptURL`) instead of strings for those attributes that require them, and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types).
> See [Security considerations](#security_considerations) for more information.

The **`setAttribute()`** method of the `Element` interface sets the value of an attribute on the specified element.
If the attribute already exists, the value is updated; otherwise a new attribute is added with the specified name and value.

If you need to work with the `Attr` node (such as cloning from another element) before adding it, you can use the `setAttributeNode()` method instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setAttribute. Licence: CC BY-SA 2.5, code examples CC0.
