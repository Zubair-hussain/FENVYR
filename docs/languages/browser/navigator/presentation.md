# Navigator: presentation property

The `presentation` read-only property of `Navigator` serves as the entry
point for the [Presentation API](https://developer.mozilla.org/en-US/docs/Web/API/Presentation_API) and
returns a reference to `Presentation` object.

## Value

A reference to `Presentation` object.

## Examples

Currently, the `navigator.presentation` property is most useful for feature checking, and, for the receiving user agent, to access the `PresentationReceiver`.

```js
// Check if the Presentation API is available in the current browser
if ("presentation" in navigator) {
  footer.textContent = navigator.presentation.receiver
    ? "Receiving presentation"
    : "(idle)";
} else {
  console.error("Presentation API is not available in this browser.");
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/presentation. Licence: CC BY-SA 2.5, code examples CC0.
