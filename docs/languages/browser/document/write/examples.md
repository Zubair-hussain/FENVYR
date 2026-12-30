# Document: write() method: Examples

### Writing TrustedHTML

This example uses the [Trusted Types API](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) to sanitize HTML strings of `<script>` elements before they are written to a document.

The example initially displays some default text and a button.
When the button is clicked, the current document is opened, three strings of HTML are converted to `TrustedHTML` instances and written into the document, and the document is then closed.
This replaces the document in the example frame, including the original HTML for the button and the JavaScript that made the update!

#### HTML

```html
<p>Some original document content.</p>
<button id="replace" type="button">Replace document content</button>
```

#### JavaScript

First we use the `Window.trustedTypes` property to access the global `TrustedTypePolicyFactory`, and use its `createPolicy()` method to define a policy called `"docPolicy"`.

The new policy defines a transformation function `createHTML()` for creating the `TrustedHTML` objects that we will pass to the `write()` method.
This method can do anything it likes with the input string: the trusted types API just requires that you pass the input through a policy transformation function, not that the transformation function does anything in particular.

You'd use the method to [sanitize](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS#sanitization) the input by removing potentially unsafe features such as `<script>` tags or event handler attributes.
Sanitization is hard to get right, so this process typically uses a reputable third-party library such as [DOMPurify](https://github.com/cure53/DOMPurify).

For the purposes of demonstration, here we implement a rudimentary "sanitizer" that replaces `<` symbols in script opening and closing tags with the `&lt;` character.

```js
const policy = trustedTypes.createPolicy("docPolicy", {
  createHTML(string) {
    return string
      .replace("<script", "&lt;script")
      .replace("</script", "&lt;/script");
  },
});
```

We can then use the `TrustedTypePolicy.createHTML()` method on the returned policy to create `TrustedHTML` objects from our original input strings.
These are then passed to the `write()` function when the user clicks the button.

```js
const oneInput = "<h1>Out with the old</h1>";
const twoInput = "<p>in with the new!</p>";
const threeInput = "<script>alert('evil afoot')<" + "/script>";
const replace = document.querySelector("#replace");

replace.addEventListener("click", () => {
  document.open();
  document.write(
    policy.createHTML(oneInput),
    policy.createHTML(twoInput),
    policy.createHTML(threeInput),
  );
  document.close();
});
```

#### Results

Press the button and note that the HTML elements that we trust (in this example) are injected, but the untrusted `<script>` element is now rendered as plain text.

### Writing strings

This is the same as the preceding example, except that trusted types are not used or enforced.
We're writing unsanitized strings, which may provide a path for [XSS attacks](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS).

The example initially displays some default text and a button.
When the button is clicked, the current document is opened, three strings of HTML are written into the document, and the document is then closed.
This replaces the document in the example frame, including the original HTML for the button and the JavaScript that made the update.

#### HTML

```html
<p>Some original document content.</p>
<button id="replace" type="button">Replace document content</button>
```

#### JavaScript

```js
const replace = document.querySelector("#replace");

const oneInput = "<h1>Out with the old</h1>";
const twoInput = "<p>in with the new!</p>";
const threeInput = "<script>alert('evil afoot')<" + "/script>";

replace.addEventListener("click", () => {
  document.open();
  document.write(oneInput, twoInput, threeInput);
  document.close();
});
```

#### Results

Press the button and note that all the HTML elements are injected.
This includes the `<script>` element, which in a real application might have executed harmful code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/write. Licence: CC BY-SA 2.5, code examples CC0.
