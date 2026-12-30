# Reflect: Static methods

- `Reflect.apply()`
  - : Calls a `target` function with arguments as specified by the `argumentsList` parameter. See also `Function.prototype.apply()`.
- `Reflect.construct()`
  - : The [`new` operator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/new) as a function. Equivalent to calling `new target(...argumentsList)`. Also provides the option to specify a different prototype.
- `Reflect.defineProperty()`
  - : Similar to `Object.defineProperty()`. Returns a boolean that is `true` if the property was successfully defined.
- `Reflect.deleteProperty()`
  - : The [`delete` operator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/delete) as a function. Equivalent to calling `delete target[propertyKey]`.
- `Reflect.get()`
  - : Returns the value of the property. Works like getting a property from an object (`target[propertyKey]`) as a function.
- `Reflect.getOwnPropertyDescriptor()`
  - : Similar to `Object.getOwnPropertyDescriptor()`. Returns a property descriptor of the given property if it exists on the object, `undefined` otherwise.
- `Reflect.getPrototypeOf()`
  - : Same as `Object.getPrototypeOf()`.
- `Reflect.has()`
  - : Returns a boolean indicating whether the target has the property. Either as own or inherited. Works like the [`in` operator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/in) as a function.
- `Reflect.isExtensible()`
  - : Same as `Object.isExtensible()`. Returns a boolean that is `true` if the target is extensible.
- `Reflect.ownKeys()`
  - : Returns an array of the target object's own (not inherited) property keys.
- `Reflect.preventExtensions()`
  - : Similar to `Object.preventExtensions()`. Returns a boolean that is `true` if the update was successful.
- `Reflect.set()`
  - : A function that assigns values to properties. Returns a boolean that is `true` if the update was successful.
- `Reflect.setPrototypeOf()`
  - : A function that sets the prototype of an object. Returns a boolean that is `true` if the update was successful.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Reflect. Licence: CC BY-SA 2.5, code examples CC0.
