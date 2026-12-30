# String.raw(): Syntax

```js
String.raw(strings)
String.raw(strings, sub1)
String.raw(strings, sub1, sub2)
String.raw(strings, sub1, sub2, /* …, */ subN)

String.raw`templateString`
```

### Parameters

- `strings`
  - : Well-formed template literal array object, like `{ raw: ['foo', 'bar', 'baz'] }`. Should be an object with a `raw` property whose value is an array-like object of strings.
- `sub1`, …, `subN`
  - : Contains substitution values.
- `templateString`
  - : A [template literal](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Template_literals), optionally with substitutions (`${...}`).

### Return value

The raw string form of a given template literal.

### Exceptions

- `TypeError`
  - : Thrown if the first argument doesn't have a `raw` property, or the `raw` property is `undefined` or `null`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/String/raw. Licence: CC BY-SA 2.5, code examples CC0.
