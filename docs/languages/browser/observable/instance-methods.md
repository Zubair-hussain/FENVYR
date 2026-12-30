# Observable: Instance methods

- `subscribe()` (experimental)
  - : Subscribes to a value stream, most commonly a stream of events.

### Observable-returning instance methods

- `catch()` (experimental)
  - : Returns a new observable that replaces an error from the source observable with values from another observable.
- `drop()` (experimental)
  - : Returns a new observable that skips the given number of values at the start of the source observable.
- `filter()` (experimental)
  - : Returns a new observable that emits only those values of the source observable for which the provided callback function returns a truthy value.
- `finally()` (experimental)
  - : Returns a new observable that mirrors the source observable and calls a callback when its subscription ends.
- `flatMap()` (experimental)
  - : Returns a new observable that maps each value of the source observable to an inner observable and emits the inner observables' values sequentially.
- `inspect()` (experimental)
  - : Returns a new observable that mirrors the source observable and calls callbacks to inspect its values and subscription lifecycle.
- `map()` (experimental)
  - : Returns a new observable that emits the values of the source observable, each transformed by a mapping function.
- `switchMap()` (experimental)
  - : Returns a new observable that maps each value of the source observable to an inner observable and emits values from only the latest inner observable.
- `take()` (experimental)
  - : Returns a new observable that emits the given number of values from the start of the source observable and then completes.
- `takeUntil()` (experimental)
  - : Returns a new observable that emits values from the source observable until another observable emits a value or errors.

### Promise-returning instance methods

- `every()` (experimental)
  - : Returns a promise that fulfills with a boolean indicating whether every value emitted by the source observable satisfies the provided testing function.
- `find()` (experimental)
  - : Returns a promise that fulfills with the first value emitted by the source observable that satisfies the provided testing function, or `undefined` if the source completes without a match.
- `first()` (experimental)
  - : Returns a promise that fulfills with the first value emitted by the source observable.
- `forEach()` (experimental)
  - : Returns a promise that fulfills with `undefined` when the source observable completes, after executing a callback for each emitted value.
- `last()` (experimental)
  - : Returns a promise that fulfills with the last value emitted by the source observable.
- `reduce()` (experimental)
  - : Returns a promise that fulfills with a single value obtained by combining the source observable's values using a reducer function.
- `some()` (experimental)
  - : Returns a promise that fulfills with a boolean indicating whether any value emitted by the source observable satisfies the provided testing function.
- `toArray()` (experimental)
  - : Returns a promise that fulfills with a new array containing the source observable's values in the order they were emitted.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Observable. Licence: CC BY-SA 2.5, code examples CC0.
