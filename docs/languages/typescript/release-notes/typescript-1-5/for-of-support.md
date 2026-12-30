# ES6 Modules: for..of support

TypeScript 1.5 adds support to ES6 for..of loops on arrays for ES3/ES5 as well as full support for Iterator interfaces when targeting ES6.

##### Example

The TypeScript compiler will transpile for..of arrays to idiomatic ES3/ES5 JavaScript when targeting those versions:

```ts
for (var v of expr) {
}
```

will be emitted as:

```js
for (var _i = 0, _a = expr; _i < _a.length; _i++) {
  var v = _a[_i];
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.5.html. Licence: CC BY 4.0, code MIT.
