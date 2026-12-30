# Function: prototype: Description

When a function is called with [`new`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/new), the constructor's `prototype` property will become the resulting object's prototype.

```js
function Ctor() {}
const inst = new Ctor();
console.log(Object.getPrototypeOf(inst) === Ctor.prototype); // true
```

You can read [Inheritance and the prototype chain](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Inheritance_and_the_prototype_chain#constructors) for more information about the interactions between a constructor function's `prototype` property and the resulting object's prototype.

A function having a `prototype` property is not sufficient for it to be eligible as a constructor. [Generator functions](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/function*) have a `prototype` property, but cannot be called with `new`:

```js
async function* asyncGeneratorFunction() {}
function* generatorFunction() {}
```

Instead, generator functions' `prototype` property is used when they are called _without_ `new`. The `prototype` property will become the returned [`Generator`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Generator) object's prototype.

In addition, some functions may have a `prototype` but throw unconditionally when called with `new`. For example, the [`Symbol()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/Symbol) and [`BigInt()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/BigInt/BigInt) functions throw when called with `new`, because `Symbol.prototype` and `BigInt.prototype` are only intended to provide methods for the primitive values, but the wrapper objects should not be directly constructed.

The following functions do not have `prototype`, and are therefore ineligible as constructors, even if a `prototype` property is later manually assigned:

```js
const method = { foo() {} }.foo;
const arrowFunction = () => {};
async function asyncFunction() {}
```

The following are valid constructors that have `prototype`:

```js
class Class {}
function fn() {}
```

A [bound function](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Function/bind) does not have a `prototype` property, but may be constructable. When it's constructed, the target function is constructed instead, and if the target function is constructable, it would return a normal instance.

```js
const boundFunction = function () {}.bind(null);
```

A function's `prototype` property, by default, is a plain object with one property: [`constructor`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object/constructor), which is a reference to the function itself. The `constructor` property is writable, non-enumerable, and configurable. If the function is created as a class with [`extends`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/extends), then the `prototype` object's prototype is `ParentClass.prototype` instead of `Object.prototype`.

If the `prototype` of a function is reassigned with something other than an `Object`, when the function is called with `new`, the returned object's prototype would be `Object.prototype` instead. (In other words, `new` ignores the `prototype` property and constructs a plain object.)

```js
function Ctor() {}
Ctor.prototype = 3;
console.log(Object.getPrototypeOf(new Ctor()) === Object.prototype); // true
```

Two JavaScript constructors have `prototype` properties with slightly more complicated semantics:

- `Object.prototype` serves as the root of the prototype chain for most objects. Its prototype is `null` and it does not allow resetting its prototype.
- `Proxy` is the only built-in class without a `prototype` property. `Proxy` instances have no shared prototype chain or properties given by the `Proxy` class (they each define their own behaviors).

For legacy reasons, five other JavaScript constructors have `prototype` properties that are also instances of their classes. Other than `instanceof` returning `false` (because `instanceof` checks the prototype chain), they possess all the private slots and instance properties of actual instances.

- `Array.prototype` is an `Array` object that's initially empty. You can pass it to `Array.isArray()`, assign to its indices, read its `length`, and call methods like `Array.prototype.push(1)`.
- `Function.prototype` is a `Function` object that returns `undefined` when called with any arguments. It has a `length` property of value `0` and a `name` property of value `""`. It cannot be constructed and has no `prototype` property.
- `Number.prototype` is a `Number` object that wraps the value `0`.
- `Boolean.prototype` is a `Boolean` object that wraps the value `false`.
- `String.prototype` is a `String` object that wraps the value `""`. It has a `length` property of value `0`.

`RegExp.prototype` used to be a `RegExp` object, but it's now a plain object special-cased by the `source` and different flag accessors like `global`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Function/prototype. Licence: CC BY-SA 2.5, code examples CC0.
