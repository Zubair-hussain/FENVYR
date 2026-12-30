# Promise() constructor

The **`Promise()`** constructor creates `Promise` objects. It is primarily used to wrap callback-based APIs that do not already support promises.

```js
const promise1 = new Promise((resolve, reject) => {
  setTimeout(() => {
    resolve("foo");
  }, 300);
});

promise1.then((value) => {
  console.log(value);
  // Expected output: "foo"
});

console.log(promise1);
// Expected output: [object Promise]
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Promise/Promise. Licence: CC BY-SA 2.5, code examples CC0.
