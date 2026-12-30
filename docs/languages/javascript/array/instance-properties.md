# Array: Instance properties

These properties are defined on `Array.prototype` and shared by all `Array` instances.

- `Array.prototype.constructor`
  - : The constructor function that created the instance object. For `Array` instances, the initial value is the `Array` constructor.
- [`Array.prototype[Symbol.unscopables]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/Symbol.unscopables)
  - : Contains property names that were not included in the ECMAScript standard prior to the ES2015 version and that are ignored for [`with`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/with) statement-binding purposes.

These properties are own properties of each `Array` instance.

- `length`
  - : Reflects the number of elements in an array.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Array. Licence: CC BY-SA 2.5, code examples CC0.
