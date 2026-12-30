# Observable: Examples

### Obtaining an observable from an EventTarget

This example displays the mouse coordinates in a `<p>` element only when the pointer moves over a `<div>` element. The pipeline filters the body's `mousemove` events by their target and extracts the coordinates. For the page setup, see [Transforming an observable](https://developer.mozilla.org/en-US/docs/Web/API/Observable_API/Using_observables#transforming_an_observable).

```js
const outputElem = document.querySelector("p");

document.body
  .when("mousemove")
  .filter((e) => e.target.matches("div"))
  .map((e) => ({ x: e.clientX, y: e.clientY }))
  .subscribe((p) => {
    outputElem.textContent = `${p.x},${p.y}`;
  });
```

For more working examples, see [Using observables](https://developer.mozilla.org/en-US/docs/Web/API/Observable_API/Using_observables).

### Creating a custom observable

This function creates an observable that emits an increasing count at a specified interval. It completes on the interval after the requested number of values has been emitted. The teardown callback clears the interval when the subscription ends, including when all observers unsubscribe. For a button-driven counter using this producer, see [Teardown](https://developer.mozilla.org/en-US/docs/Web/API/Observable_API/Creating_observables#teardown).

> [!NOTE]
> This shared-subscription behavior may change. A [proposal to give each observer its own `Subscriber`](https://github.com/WICG/observable/issues/217) would make each subscription start a separate execution instead of reusing an active subscription.

```js
function makeTimer(timerInterval, iterations = Infinity) {
  return new Observable((subscriber) => {
    let i = 1;
    const interval = setInterval(() => {
      if (i === iterations + 1) {
        subscriber.complete();
      } else {
        subscriber.next(i);
      }
      i++;
    }, timerInterval);
    subscriber.addTeardown(() => {
      clearInterval(interval);
    });
  });
}
```

For more working examples, see [Creating custom observables](https://developer.mozilla.org/en-US/docs/Web/API/Observable_API/Creating_observables).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Observable. Licence: CC BY-SA 2.5, code examples CC0.
