# Iterator.zip(): Description

The `Iterator.zip()` function behaves like a [transpose](https://en.wikipedia.org/wiki/Transpose) operation, yielding arrays containing the elements at matching positions in each of the inputs. If we represent iterables as arrays, the input may looks like this:

```js
[
  [a1, a2, a3, a4], // Iterable a
  [b1, b2, b3], // Iterable b
  [c1, c2, c3, c4, c5], // Iterable c
];
```

The resulting iterator, regardless of the options, will start by yielding the following arrays:

```js
[a1, b1, c1];
[a2, b2, c2];
[a3, b3, c3];
```

After the first three arrays are yielded, the input iterable `b` is exhausted on the fourth `next()` call—it returns `{ done: true }`. What happens next depends on the `mode` option. If `mode` is `"shortest"` (the default), the resulting iterator stops here: the other two input iterators are [closed](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#errors_during_iteration). If `mode` is `"strict"`, an error is thrown because the other two iterables are _not_ finished when the second one yields the result `{ done: true }`. If `mode` is `"longest"`, the resulting iterator continues yielding arrays, filling missing values. For example, if `padding` is not provided, it defaults to `undefined`:

```js
[a4, undefined, c4];
[undefined, undefined, c5];
```

If `padding` is provided as an iterable, because there are three input iterables, the first three values from the `padding` iterable are used to fill missing values. Let's suppose that `padding` is an array with values `[p1, p2, p3]`. Then `p2` is used to fill the missing value from the input iterable `b`, and `p1` is used to fill the missing value from the input iterable `a`:

```js
[a4, p2, c4];
[p1, p2, c5];
```

If the `padding` iterable has fewer than three values, the remaining missing values are filled with `undefined`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Iterator/zip. Licence: CC BY-SA 2.5, code examples CC0.
