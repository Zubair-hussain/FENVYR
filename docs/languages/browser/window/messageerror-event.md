# Window: messageerror event

The `messageerror` event is fired on a `Window` object when it receives a message that can't be deserialized.

This event is not cancellable and does not bubble.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("messageerror", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onmessageerror = (event) => { }
```

## Event type

A `MessageEvent`. Inherits from `Event`.

## Examples

Listen for `messageerror` using `addEventListener()`:

```js
window.addEventListener("messageerror", (event) => {
  console.error(event);
});
```

The same, but using the `onmessageerror` event handler property (but note that this replaces other event listeners added using `onmessageerror`, if any):

```js
window.onmessageerror = (event) => {
  console.error(event);
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/messageerror_event. Licence: CC BY-SA 2.5, code examples CC0.
