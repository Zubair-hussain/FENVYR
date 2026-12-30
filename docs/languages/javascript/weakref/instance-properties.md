# WeakRef: Instance properties

These properties are defined on `WeakRef.prototype` and shared by all `WeakRef` instances.

- `WeakRef.prototype.constructor` (optional)
  - : The constructor function that created the instance object. For `WeakRef` instances, the initial value is the `WeakRef` constructor.

    > [!NOTE]
    > This property is marked as "normative optional" in the specification, which means a conforming implementation may not expose the `constructor` property. This prevents arbitrary code from obtaining the `WeakRef` constructor and being able to observe garbage collection. However, all major engines do expose it by default.

- `WeakRef.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"WeakRef"`. This property is used in `Object.prototype.toString()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/WeakRef. Licence: CC BY-SA 2.5, code examples CC0.
