# ByteLengthQueuingStrategy

The **`ByteLengthQueuingStrategy`** interface of the [Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API) provides a built-in byte length queuing strategy that can be used when constructing streams.

## Constructor

- `ByteLengthQueuingStrategy()`
  - : Creates a new `ByteLengthQueuingStrategy` object instance.

## Instance properties

- `ByteLengthQueuingStrategy.highWaterMark` (read-only)
  - : The total number of bytes that can be contained in the internal queue before [backpressure](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Concepts#backpressure) is applied.

## Instance methods

- `ByteLengthQueuingStrategy.size()`
  - : Returns the given chunk's `byteLength` property.

## Examples

```js
const queueingStrategy = new ByteLengthQueuingStrategy({ highWaterMark: 1024 });

const readableStream = new ReadableStream(
  {
    start(controller) {
      // …
    },
    pull(controller) {
      // …
    },
    cancel(err) {
      console.log("stream error:", err);
    },
  },
  queueingStrategy,
);

const size = queueingStrategy.size(chunk);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ByteLengthQueuingStrategy. Licence: CC BY-SA 2.5, code examples CC0.
