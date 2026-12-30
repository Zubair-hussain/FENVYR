# Worker

The **`Worker`** interface of the [Web Workers API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API) represents a background task that can be created via script, which can send messages back to its creator.

Creating a worker is done by calling the `Worker("path/to/worker/script")` constructor.

Workers may themselves spawn new workers, as long as those workers are hosted at the same [origin](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy) as the parent page.

Note that not all interfaces and functions are available to web workers. See [Functions and classes available to Web Workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Functions_and_classes_available_to_workers) for details.

## Constructors

- `Worker()`
  - : Creates a dedicated web worker that executes the script at the specified URL. This also works for [Blob URLs](https://developer.mozilla.org/en-US/docs/Web/API/Blob).

## Instance properties

_Inherits properties from its parent, `EventTarget`._

## Instance methods

_Inherits methods from its parent, `EventTarget`._

- `Worker.postMessage()`
  - : Sends a message — consisting of any JavaScript object — to the worker's inner scope.
- `Worker.terminate()`
  - : Immediately terminates the worker. This does not let worker finish its operations; it is halted at once. [`ServiceWorker`](https://developer.mozilla.org/en-US/docs/Web/API/ServiceWorker) instances do not support this method.

## Events

- [`error`](https://developer.mozilla.org/en-US/docs/Web/API/Worker/error_event)
  - : Fires when an error occurs in the worker.
- [`message`](https://developer.mozilla.org/en-US/docs/Web/API/Worker/message_event)
  - : Fires when the worker's parent receives a message from that worker.
- [`messageerror`](https://developer.mozilla.org/en-US/docs/Web/API/Worker/messageerror_event)
  - : Fires when a `Worker` object receives a message that can't be [deserialized](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Structured_clone_algorithm).

## Example

The following code snippet creates a `Worker` object using the `Worker()` constructor, then uses the worker object:

```js
const myWorker = new Worker("/worker.js");
const first = document.querySelector("input#number1");
const second = document.querySelector("input#number2");

first.onchange = () => {
  myWorker.postMessage([first.value, second.value]);
  console.log("Message posted to worker");
};
```

For a full example, see our [Basic dedicated worker example](https://github.com/mdn/dom-examples/tree/main/web-workers/simple-web-worker) ([run dedicated worker](https://mdn.github.io/dom-examples/web-workers/simple-web-worker/)).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Worker. Licence: CC BY-SA 2.5, code examples CC0.
