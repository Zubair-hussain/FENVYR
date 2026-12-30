# AbortController

The **`AbortController`** interface represents a controller object that allows you to abort one or more Web requests as and when desired.

You can create a new `AbortController` object using the `AbortController()` constructor. Communicating with an asynchronous operation is done using an `AbortSignal` object.

## Constructor

- `AbortController()`
  - : Creates a new `AbortController` object instance.

## Instance properties

- `AbortController.signal` (read-only)
  - : Returns an `AbortSignal` object instance, which can be used to communicate with, or to abort, an asynchronous operation.

## Instance methods

- `AbortController.abort()`
  - : Aborts an asynchronous operation before it has completed. This is able to abort [fetch requests](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch), consumption of any response bodies, and streams.

## Examples

See the [`AbortSignal` page](https://developer.mozilla.org/en-US/docs/Web/API/AbortSignal#examples) for usage examples.

You can find a [full working example on GitHub](https://github.com/mdn/dom-examples/tree/main/abort-api); you can also see it [running live](https://mdn.github.io/dom-examples/abort-api/).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AbortController. Licence: CC BY-SA 2.5, code examples CC0.
