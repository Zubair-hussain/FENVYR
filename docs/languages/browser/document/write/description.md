# Document: write() method: Description

`document.write()` parses the markup text in the objects passed as parameters into the open document's object model (DOM), in the order that the parameters are specified.

Because `document.write()` writes to the document **stream**, calling `document.write()` on a closed (loaded) document (without first calling `document.open()`) automatically calls `document.open()`, which will clear the document.

The exception is that if the `document.write()` call is embedded within an inline HTML `<script>` tag, then it will not automatically call `document.open()`:

```html
<script>
  document.write("<h1>Main title</h1>");
</script>
```

`document.write()` (and `document.writeln`) cannot be used with XML or XHTML, and attempting to do so will throw an `InvalidStateError` exception.
This is the case if opening a local file with a .xhtml file extension or for any document served with an `application/xhtml+xml` MIME type.
More information is available in the [W3C XHTML FAQ](https://www.w3.org/MarkUp/2004/xhtml-faq#docwrite).

Using `document.write()` in [deferred](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script#defer) or [asynchronous](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script#async) scripts will be ignored and you'll get a message like "A call to `document.write()` from an asynchronously-loaded external script was ignored" in the error console.

In Edge only, calling `document.write()` more than once in an `<iframe>` causes the error "SCRIPT70: Permission denied".

### Security considerations

The method is a possible vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, where potentially unsafe strings provided by a user are injected into the DOM without first being sanitized.
While the method may block `<script>` elements from executing when they are injected in some browsers (see [Intervening against document.write()](https://developer.chrome.com/blog/removing-document-write/) for Chrome), it is susceptible to many other ways that attackers can craft HTML to run malicious JavaScript.

You can mitigate these issues by always passing `TrustedHTML` objects instead of strings, and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) using the [`require-trusted-types-for`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/require-trusted-types-for) CSP directive.
This ensures that the input is passed through a transformation function, which has the chance to [sanitize](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS#sanitization) the input to remove potentially dangerous markup (such as `<script>` elements and event handler attributes), before it is injected.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/write. Licence: CC BY-SA 2.5, code examples CC0.
