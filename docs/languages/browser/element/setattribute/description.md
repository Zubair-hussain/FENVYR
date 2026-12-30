# Element: setAttribute() method: Description

**`setAttribute()`** sets the value of an attribute on the specified element.
If the attribute already exists, the value is updated; otherwise a new attribute is added with the specified name and value.

To set the value of a Boolean attribute, such as `disabled`, you can specify any value.
It doesn't matter what value you use; if the attribute is present, its value is considered to be `true`.
By convention we enable boolean attributes by setting their value to either the name of the attribute or the empty string (`""`).
The absence of a boolean attribute means its value is `false`; you must call `Element.removeAttribute()` to "undo" the effect of enabling a boolean attribute

To get the current value of an attribute, use `getAttribute()`; to remove an attribute, call `removeAttribute()`.

### Security considerations

[Some attributes](#value) can be used as a vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, where potentially unsafe strings provided by a user are injected into the DOM without first being sanitized, or scripts are run that might contain malicious code.

For example, the following code shows how a potentially untrusted string provided by a user would be executed when the button is pressed.

```js
const button = document.querySelector("button");
const potentiallyUnsafeString = "alert(1)";
button.setAttribute("onclick", potentiallyUnsafeString);
```

You might similarly inject untrusted HTML into the DOM by setting the `HTMLIFrameElement.srcdoc` attribute, or by supplying an untrusted URL to the `HTMLScriptElement.src` or `SVGScriptElement.href` attributes.

You can mitigate these issues by always assigning the appropriate trusted type object (`TrustedHTML`, `TrustedScript`, or `TrustedScriptURL`) for each property instead of strings, and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) using the [`require-trusted-types-for`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/require-trusted-types-for) CSP directive.
This ensures that the input is passed through a transformation function which might, for example, remove potentially dangerous markup from HTML before it is injected.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setAttribute. Licence: CC BY-SA 2.5, code examples CC0.
