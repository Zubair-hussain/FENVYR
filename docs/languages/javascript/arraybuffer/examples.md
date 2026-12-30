# ArrayBuffer: Examples

### Creating an ArrayBuffer

In this example, we create a 8-byte buffer with an `Int32Array` view referring to the buffer:

```js
const buffer = new ArrayBuffer(8);
const view = new Int32Array(buffer);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/ArrayBuffer. Licence: CC BY-SA 2.5, code examples CC0.
