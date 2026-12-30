# PageTransitionEvent

The **`PageTransitionEvent`** event object is available inside handler functions for the [`pageshow`](https://developer.mozilla.org/en-US/docs/Web/API/Window/pageshow_event) and [`pagehide`](https://developer.mozilla.org/en-US/docs/Web/API/Window/pagehide_event) events, fired when a document is being loaded or unloaded.

## Constructor

- `PageTransitionEvent()`
  - : Creates a new `PageTransitionEvent` object.

## Instance properties

_This interface also inherits properties from its parent, `Event`._

- `PageTransitionEvent.persisted` (read-only)
  - : Indicates if the document is loading from a cache.

## Example

```js
window.addEventListener("pageshow", (event) => {
  if (event.persisted) {
    alert("The page was cached by the browser");
  } else {
    alert("The page was NOT cached by the browser");
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PageTransitionEvent. Licence: CC BY-SA 2.5, code examples CC0.
