# Navigator: serviceWorker property

The **`serviceWorker`** read-only property of the `Navigator` interface returns the `ServiceWorkerContainer` object for the [associated document](https://html.spec.whatwg.org/multipage/browsers.html#concept-document-window), which provides access to registration, removal, upgrade, and communication with the `ServiceWorker`.

The feature may not be available in private mode.

Note that a worker can similarly access the `ServiceWorkerContainer` for a document using `WorkerNavigator.serviceWorker`.

## Value

`ServiceWorkerContainer`.

## Examples

This code checks if the browser supports service workers.

```js
if ("serviceWorker" in navigator) {
  // Supported!
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/serviceWorker. Licence: CC BY-SA 2.5, code examples CC0.
