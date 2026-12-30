# Object.assign(): Syntax

```js
Object.assign(target)
Object.assign(target, source1)
Object.assign(target, source1, source2)
Object.assign(target, source1, source2, /* …, */ sourceN)
```

### Parameters

- `target`
  - : The target object — what to apply the sources' properties to, which is returned after it is modified. If a primitive value is provided as the target, it will be converted to an object.
- `source1`, …, `sourceN`
  - : The source object(s) — objects containing the properties you want to apply.

### Return value

The target object.

### Exceptions

- `TypeError`
  - : Thrown in one of the following cases:
    - The `target` parameter is [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) or `undefined`.
    - Assignment of a property on the target object fails; for example, because the property is non-writable on the target object, or because its setter throws an error.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Object/assign. Licence: CC BY-SA 2.5, code examples CC0.
