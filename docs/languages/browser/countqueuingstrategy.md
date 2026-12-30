# CountQueuingStrategy

The **`CountQueuingStrategy`** interface of the [Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API) provides a built-in chunk counting queuing strategy that can be used when constructing streams.

## Constructor

- `CountQueuingStrategy()`
  - : Creates a new `CountQueuingStrategy` object instance.

## Instance properties

- `CountQueuingStrategy.highWaterMark` (read-only)
  - : The total number of chunks that can be contained in the internal queue before [backpressure](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Concepts#backpressure) is applied.

## Instance methods

- `CountQueuingStrategy.size()`
  - : Always returns `1`.

## Examples

```js
const queueingStrategy = new CountQueuingStrategy({ highWaterMark: 1 });

const writableStream = new WritableStream(
  {
    // Implement the sink
    write(chunk) {
      // …
    },
    close() {
      // …
    },
    abort(err) {
      console.log("Sink error:", err);
    },
  },
  queueingStrategy,
);

const size = queueingStrategy.size();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CountQueuingStrategy. Licence: CC BY-SA 2.5, code examples CC0.
