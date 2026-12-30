# Iterator.concat(): Syntax

```js
Iterator.concat(it)
Iterator.concat(it1, it2)
Iterator.concat(it1, it2, /* …, */ itN)
```

### Parameters

- `it1`, `it2`, …, `itN`
  - : An object that implements the [iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterable_protocol) protocol. [Iterators](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterator_protocol) which are not also iterable cannot be passed directly to this method; they must first be wrapped using `Iterator.from()`.

### Return value

A new `Iterator` object that yields the values from each of the input iterables in sequence.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Iterator/concat. Licence: CC BY-SA 2.5, code examples CC0.
