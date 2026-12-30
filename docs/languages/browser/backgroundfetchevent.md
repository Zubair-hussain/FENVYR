# BackgroundFetchEvent

> This is experimental.

The **`BackgroundFetchEvent`** interface of the `Background Fetch API` is the event type for background fetch events dispatched on the `service worker global scope`.

It is the event type passed to `backgroundfetchclick` event and `backgroundfetchabort` event.

## Constructor

- `BackgroundFetchEvent()` (experimental)
  - : Creates a new `BackgroundFetchEvent` object. This constructor is not typically used, as the browser creates these objects itself and provides them to background fetch event callbacks.

## Instance properties

_Also inherits properties from its parent, `ExtendableEvent`._

- `BackgroundFetchEvent.registration` (read-only) (experimental)
  - : Returns the `BackgroundFetchRegistration` that the event was initialized to.

## Instance methods

_Also inherits methods from its parent, `ExtendableEvent`._

None.

## Examples

In this example, if the user clicks on the user interface displaying the download progress, a new window will open. The current `BackgroundFetchRegistration` is returned by calling `event.registration`.

```js
addEventListener("backgroundfetchclick", (event) => {
  const bgFetch = event.registration;

  if (bgFetch.result === "success") {
    clients.openWindow("/latest-podcasts");
  } else {
    clients.openWindow("/download-progress");
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/BackgroundFetchEvent. Licence: CC BY-SA 2.5, code examples CC0.
