# Object.assign()

The **`Object.assign()`** static method
copies all `enumerable`
`own properties` from one or more
_source objects_ to a _target object_. It returns the modified target
object.

```js
const target = { a: 1, b: 2 };
const source = { b: 4, c: 5 };

const returnedTarget = Object.assign(target, source);

console.log(target);
// Expected output: Object { a: 1, b: 4, c: 5 }

console.log(returnedTarget === target);
// Expected output: true
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Object/assign. Licence: CC BY-SA 2.5, code examples CC0.
