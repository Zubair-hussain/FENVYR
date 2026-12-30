# MediaStreamEvent

> This is not standard.

The **`MediaStreamEvent`** interface represents events that occurs in relation to a `MediaStream`. Two events of this type can be thrown: `addstream` and `removestream`.

## Constructors

- `MediaStreamEvent()` (deprecated) (not standard)
  - : Returns a new `MediaStreamEvent`. It takes two parameters, the first being a string representing the type of the event; the second a dictionary containing the `MediaStream` it refers to.

## Instance properties

_A `MediaStreamEvent` being an `Event`, this event also implements these properties_.

- `MediaStreamEvent.stream` (read-only) (deprecated) (not standard)
  - : Contains the `MediaStream` containing the stream associated with the event.

## Instance methods

A `MediaStreamEvent` being an `Event`, this event also implements these properties. There is no specific `MediaStreamEvent` method.

## Examples

```js
pc.onaddstream = (ev) => {
  alert(`A stream (id: '${ev.stream.id}') has been added to this connection.`);
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaStreamEvent. Licence: CC BY-SA 2.5, code examples CC0.
