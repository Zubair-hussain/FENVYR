# PromiseRejectionEvent

The **`PromiseRejectionEvent`** interface represents events which are sent to the global script context when JavaScript `Promise`s are rejected. These events are particularly useful for telemetry and debugging purposes.

For details, see [Promise rejection events](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Using_promises#promise_rejection_events).

## Constructor

- `PromiseRejectionEvent()`
  - : Creates a `PromiseRejectionEvent` event, given the type of event ([`unhandledrejection`](https://developer.mozilla.org/en-US/docs/Web/API/Window/unhandledrejection_event) or [`rejectionhandled`](https://developer.mozilla.org/en-US/docs/Web/API/Window/rejectionhandled_event)) and other details.

## Instance properties

_Also inherits properties from its parent `Event`_.

- `PromiseRejectionEvent.promise` (read-only)
  - : The JavaScript `Promise` that was rejected.
- `PromiseRejectionEvent.reason` (read-only)
  - : A value or `Object` indicating why the promise was rejected, as passed to `Promise.reject()`.

## Instance methods

_This interface has no unique methods; inherits methods from its parent `Event`_.

## Events

- `rejectionhandled`
  - : Fired when a JavaScript `Promise` is rejected, and after the rejection is handled by the promise's rejection handling code.
- `unhandledrejection`
  - : Fired when a JavaScript `Promise` is rejected but there is no rejection handler to deal with the rejection.

## Examples

This simple example catches unhandled promise rejections and logs them for debugging purposes.

```js
window.onunhandledrejection = (e) => {
  console.log(e.reason);
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PromiseRejectionEvent. Licence: CC BY-SA 2.5, code examples CC0.
