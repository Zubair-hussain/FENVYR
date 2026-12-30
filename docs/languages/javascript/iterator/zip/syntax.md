# Iterator.zip(): Syntax

```js
Iterator.zip(iterables)
Iterator.zip(iterables, options)
```

### Parameters

- `iterables`
  - : An iterable of iterables whose elements are aggregated. It must be [iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterable_protocol) and cannot be an [iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterator_protocol). It should be finite, although its elements can be infinite iterables. Each element must implement either the [iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterable_protocol) protocol or, failing that, the [iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterator_protocol) protocol. Strings are rejected: to zip strings, convert them to iterators explicitly using `Iterator.from()`.
- `options` (optional)
  - : An object specifying behavior in case of inconsistent input lengths. It may have the following properties:
    - `mode` (optional)
      - : One of the following:
        - `"shortest"` (default): The resulting iterator stops when one input iterable is exhausted.
        - `"longest"`: The resulting iterator stops when all input iterables are exhausted. Missing values from shorter iterables are filled according to the `padding` option.
        - `"strict"`: A `TypeError` is thrown if not all input iterables finish at the same time.
    - `padding` (optional)
      - : An iterable object (not iterator). Only retrieved and validated when `mode` is `"longest"`. If `undefined` or absent, missing values from shorter iterables are filled with `undefined` (which is equivalent to passing an empty iterable). If an iterable is provided, it is iterated for the number of times equal to the number of elements in `iterables` _as soon as `Iterator.zip()` is called_. `padding[i]` is used for missing values for `iterables[i]` (assuming `padding` and `iterables` are provided as arrays; they don't have to be). If `padding` is shorter than `iterables`, `undefined` is used for the remaining iterables.

### Return value

A new `Iterator` object. Each of its elements is an array with length equal to the number of input iterables, containing the elements from each input iterable at the corresponding position. If the `iterables` object is empty, the resulting iterator is created as completed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Iterator/zip. Licence: CC BY-SA 2.5, code examples CC0.
