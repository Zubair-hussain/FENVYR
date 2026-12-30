# Document: currentScript property

The **`currentScript`** read-only property of the `Document` interface returns the `<script>` element whose script is currently being processed and [isn't a JavaScript module](https://github.com/whatwg/html/issues/997). (For modules use [`import.meta`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import.meta) instead.)

It's important to note that this will not reference the `<script>`
element if the code in the script is being called as a callback or event handler; it
will only reference the element while it's initially being processed.

## Value

A `HTMLScriptElement` or null.

## Examples

This example checks to see if the script is being executed asynchronously:

```js
if (document.currentScript.async) {
  console.log("Executing asynchronously");
} else {
  console.log("Executing synchronously");
}
```

[View Live Examples](https://mdn.dev/archives/media/samples/html/currentScript.html)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/currentScript. Licence: CC BY-SA 2.5, code examples CC0.
