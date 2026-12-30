# Iterator: Instance properties

These properties are defined on `Iterator.prototype` and shared by all `Iterator` instances.

- `Iterator.prototype.constructor`
  - : The constructor function that created the instance object. For `Iterator` instances, the initial value is the `Iterator` constructor.
- `Iterator.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"Iterator"`. This property is used in `Object.prototype.toString()`.

> [!NOTE]
> Unlike most other built-in classes, the `constructor` and `[Symbol.toStringTag]` properties of `Iterator.prototype` are implemented as getter-setter pairs and not ordinary data properties. This is because of a [web compatibility issue](https://github.com/tc39/proposal-iterator-helpers/issues/286). The setter mimics a non-writable data property (assigning to it fails) but allows subclasses to create their own such properties via assignment.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Iterator. Licence: CC BY-SA 2.5, code examples CC0.
