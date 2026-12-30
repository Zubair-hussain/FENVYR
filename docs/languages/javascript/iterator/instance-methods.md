# Iterator: Instance methods

- `Iterator.prototype.chunks()`
  - : Returns a new iterator helper object that splits the elements from the original iterator into consecutive array chunks. Each time the helper is iterated, it gets the specified number of elements from the underlying iterator and yields them together.
- `Iterator.prototype.drop()`
  - : Returns a new iterator helper object that skips the given number of elements at the start of this iterator.
- `Iterator.prototype.every()`
  - : Returns `false` if it finds an element that does not satisfy the provided testing function. Otherwise, if the iterator is exhausted without finding such an element, it returns `true`.
- `Iterator.prototype.filter()`
  - : Returns a new iterator helper object that yields only those elements of the iterator for which the provided callback function returns `true`.
- `Iterator.prototype.find()`
  - : Returns the first element produced by the iterator that satisfies the provided testing function. If no values satisfy the testing function, `undefined` is returned.
- `Iterator.prototype.flatMap()`
  - : Returns a new iterator helper object that takes each element in the original iterator, runs it through a mapping function, and yields elements returned by the mapping function (which are contained in another iterator or iterable).
- `Iterator.prototype.forEach()`
  - : Executes a provided function once for each element produced by the iterator.
- `Iterator.prototype.includes()`
  - : Returns `true` if an element produced by the iterator is equal to the given value. Otherwise, if the iterator is exhausted without finding such an element, it returns `false`.
- `Iterator.prototype.join()`
  - : Returns a string that is the concatenation of all elements produced by the iterator, separated by commas or a specified separator string.
- `Iterator.prototype.map()`
  - : Returns a new iterator helper object that yields elements of the iterator, each transformed by a mapping function.
- `Iterator.prototype.reduce()`
  - : Executes a user-supplied "reducer" callback function on each element produced by the iterator, passing in the return value from the calculation on the preceding element. The final result of running the reducer across all elements is a single value.
- `Iterator.prototype.some()`
  - : Returns `true` if it finds an element that satisfies the provided testing function. Otherwise, if the iterator is exhausted without finding such an element, it returns `false`.
- `Iterator.prototype.take()`
  - : Returns a new iterator helper object that yields the given number of elements in this iterator and then terminates.
- `Iterator.prototype.toArray()`
  - : Creates a new `Array` instance populated with the elements yielded from the iterator.
- `Iterator.prototype.windows()`
  - : Returns a new iterator helper object that yields a sliding window of elements. Each time the helper is iterated, it yields an array removing the first element from the previous iteration and adding the next element from the original iterator.
- [`Iterator.prototype[Symbol.dispose]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator/Symbol.dispose)
  - : Calls the `return()` method of `this`, if it exists. This implements the _disposable protocol_ and allows it to be disposed when used with `using` or `await using`.
- [`Iterator.prototype[Symbol.iterator]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator/Symbol.iterator)
  - : Returns the iterator object itself. This allows iterator objects to also be iterable.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Iterator. Licence: CC BY-SA 2.5, code examples CC0.
