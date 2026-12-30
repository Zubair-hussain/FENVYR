# DataView: Instance properties

These properties are defined on `DataView.prototype` and shared by all `DataView` instances.

- `DataView.prototype.buffer`
  - : Returns the `ArrayBuffer` referenced by the `DataView`.
- `DataView.prototype.byteLength`
  - : Returns the length (in bytes) of the `DataView`.
- `DataView.prototype.byteOffset`
  - : Returns the offset (in bytes) of the `DataView` from the start of its `ArrayBuffer`.
- `DataView.prototype.constructor`
  - : The constructor function that created the instance object. For `DataView` instances, the initial value is the `DataView` constructor.
- `DataView.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"DataView"`. This property is used in `Object.prototype.toString()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/DataView. Licence: CC BY-SA 2.5, code examples CC0.
