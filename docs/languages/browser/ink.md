# Ink

> This is experimental.

The **`Ink`** interface of the [Ink API](https://developer.mozilla.org/en-US/docs/Web/API/Ink_API) provides access to `DelegatedInkTrailPresenter` objects for the application to use to render ink strokes.

## Instance methods

- `requestPresenter()` (experimental)
  - : Returns a `Promise` that fulfills with a `DelegatedInkTrailPresenter` object to handle rendering strokes.

## Example

```js
async function inkInit() {
  const ink = navigator.ink;
  let presenter = await ink.requestPresenter({ presentationArea: canvas });

  // …
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Ink. Licence: CC BY-SA 2.5, code examples CC0.
