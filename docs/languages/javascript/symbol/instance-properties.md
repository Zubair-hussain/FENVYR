# Symbol: Instance properties

These properties are defined on `Symbol.prototype` and shared by all `Symbol` instances.

- `Symbol.prototype.constructor`
  - : The constructor function that created the instance object. For `Symbol` instances, the initial value is the `Symbol` constructor.
- `Symbol.prototype.description`
  - : A read-only string containing the description of the Symbol.
- `Symbol.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"Symbol"`. This property is used in `Object.prototype.toString()`. However, because `Symbol` also has its own [`toString()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toString) method, this property is not used unless you call [`Object.prototype.toString.call()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Function/call) with a symbol as `thisArg`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Symbol. Licence: CC BY-SA 2.5, code examples CC0.
