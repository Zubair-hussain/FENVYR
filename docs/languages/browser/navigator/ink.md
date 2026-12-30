# Navigator: ink property

> This is experimental.

The **`ink`** read-only property of the `Navigator` interface returns an `Ink` object for the current document, providing access to [Ink API](https://developer.mozilla.org/en-US/docs/Web/API/Ink_API) functionality.

## Value

An `Ink` object.

## Example

```js
async function inkInit() {
  const ink = navigator.ink;
  let presenter = await ink.requestPresenter({ presentationArea: canvas });

  // …
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/ink. Licence: CC BY-SA 2.5, code examples CC0.
