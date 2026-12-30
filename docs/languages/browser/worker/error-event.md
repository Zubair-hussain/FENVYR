# Worker: error event

The **`error`** event of the `Worker` interface fires when an error occurs in the worker.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("error", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onerror = (event) => { }
```

## Event type

A generic `Event`.

## Example

The following code snippet creates a `Worker` object using the `Worker()` constructor and sets up an `onerror` handler on the resulting object:

```js
const myWorker = new Worker("worker.js");

myWorker.onerror = (event) => {
  console.log("There is an error with your worker!");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Worker/error_event. Licence: CC BY-SA 2.5, code examples CC0.
