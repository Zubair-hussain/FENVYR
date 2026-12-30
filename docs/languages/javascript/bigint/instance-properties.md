# BigInt: Instance properties

These properties are defined on `BigInt.prototype` and shared by all `BigInt` instances.

- `BigInt.prototype.constructor`
  - : The constructor function that created the instance object. For `BigInt` instances, the initial value is the `BigInt` constructor.
- `BigInt.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"BigInt"`. This property is used in `Object.prototype.toString()`. However, because `BigInt` also has its own [`toString()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/BigInt/toString) method, this property is not used unless you call [`Object.prototype.toString.call()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Function/call) with a BigInt as `thisArg`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/BigInt. Licence: CC BY-SA 2.5, code examples CC0.
