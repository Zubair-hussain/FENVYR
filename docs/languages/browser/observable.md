# Observable

> This is experimental.

The **`Observable`** interface of the [Observable API](https://developer.mozilla.org/en-US/docs/Web/API/Observable_API) represents a stream of values that can be subscribed to.

`Observable` objects (commonly called **observables**) can be thought of as more powerful event listeners that integrate with `EventTarget`. They improve event handling code in a similar way to how [promises](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise) improved on callbacks, simplifying code by reducing the need for nested blocks.

Observables have several methods that return a new observable, and these methods can be chained together to create a pipeline to precisely control the stream of values as desired.

There are three main ways to obtain observables:

- The `EventTarget.when()` method returns an `Observable` representing a stream of events fired on the `EventTarget`. You may also have libraries that return observables.
- You can create your own custom observables using the `Observable()` constructor.
- You can convert objects such as [promises](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise) and [iterables](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols) into observables using the static `Observable.from()` method.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Observable. Licence: CC BY-SA 2.5, code examples CC0.
