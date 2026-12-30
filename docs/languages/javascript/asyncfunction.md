# AsyncFunction

The **`AsyncFunction`** object provides methods for [async functions](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/async_function). In JavaScript, every async function is actually an `AsyncFunction` object.

Note that `AsyncFunction` is _not_ a global object. It can be obtained with the following code:

```js
const AsyncFunction = async function () {}.constructor;
```

`AsyncFunction` is a subclass of `Function`.

## Constructor

- `AsyncFunction()`
  - : Creates a new `AsyncFunction` object.

## Instance properties

_Also inherits instance properties from its parent `Function`_.

These properties are defined on `AsyncFunction.prototype` and shared by all `AsyncFunction` instances.

- `AsyncFunction.prototype.constructor`
  - : The constructor function that created the instance object. For `AsyncFunction` instances, the initial value is the `AsyncFunction` constructor.
- `AsyncFunction.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"AsyncFunction"`. This property is used in `Object.prototype.toString()`.

> [!NOTE]
> `AsyncFunction` instances do not have the [`prototype`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Function/prototype) property.

## Instance methods

_Inherits instance methods from its parent `Function`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/AsyncFunction. Licence: CC BY-SA 2.5, code examples CC0.
