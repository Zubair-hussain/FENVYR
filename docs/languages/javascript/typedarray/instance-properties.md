# TypedArray: Instance properties

These properties are defined on `TypedArray.prototype` and shared by all `TypedArray` subclass instances.

- `TypedArray.prototype.buffer`
  - : Returns the `ArrayBuffer` referenced by the typed array.
- `TypedArray.prototype.byteLength`
  - : Returns the length (in bytes) of the typed array.
- `TypedArray.prototype.byteOffset`
  - : Returns the offset (in bytes) of the typed array from the start of its `ArrayBuffer`.
- `TypedArray.prototype.constructor`
  - : The constructor function that created the instance object. `TypedArray.prototype.constructor` is the hidden `TypedArray` constructor function, but each typed array subclass also defines its own `constructor` property.
- `TypedArray.prototype.length`
  - : Returns the number of elements held in the typed array.
- `TypedArray.prototype[Symbol.toStringTag]`
  - : The initial value of the [`TypedArray.prototype[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is a getter that returns the same string as the typed array constructor's name. It returns `undefined` if the `this` value is not one of the typed array subclasses. This property is used in `Object.prototype.toString()`. However, because `TypedArray` also has its own [`toString()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/TypedArray/toString) method, this property is not used unless you call [`Object.prototype.toString.call()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Function/call) with a typed array as `thisArg`.

All `TypedArray` subclasses also have the following instance properties:

- `TypedArray.prototype.BYTES_PER_ELEMENT`
  - : Returns a number value of the element size for the different `TypedArray` objects.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/TypedArray. Licence: CC BY-SA 2.5, code examples CC0.
