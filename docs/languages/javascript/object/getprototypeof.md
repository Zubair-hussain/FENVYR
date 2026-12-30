# Object.getPrototypeOf()

The **`Object.getPrototypeOf()`** static method returns the prototype
(i.e., the value of the internal `[[Prototype]]` property) of the specified
object.

```js
const prototype = {};
const object = Object.create(prototype);

console.log(Object.getPrototypeOf(object) === prototype);
// Expected output: true
```

## Syntax

```js
Object.getPrototypeOf(obj)
```

### Parameters

- `obj`
  - : The object whose prototype is to be returned.

### Return value

The prototype of the given object, which may be [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null).

## Examples

### Using getPrototypeOf

```js
const proto = {};
const obj = Object.create(proto);
Object.getPrototypeOf(obj) === proto; // true
```

### Non-object coercion

In ES5, it will throw a `TypeError` exception if the `obj`
parameter isn't an object. In ES2015, the parameter will be coerced to an
`Object`.

```js
Object.getPrototypeOf("foo");
// TypeError: "foo" is not an object (ES5 code)
Object.getPrototypeOf("foo");
// String.prototype                  (ES2015 code)
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Object/getPrototypeOf. Licence: CC BY-SA 2.5, code examples CC0.
