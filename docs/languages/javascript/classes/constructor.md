# constructor

The **`constructor`** method is a special method of a [class](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes) for creating and initializing an object instance of that class.

> [!NOTE]
> This page introduces the `constructor` syntax. For the `constructor` property present on all objects, see `Object.prototype.constructor`.

```js
class Polygon {
  constructor() {
    this.name = "Polygon";
  }
}

const poly = new Polygon();

console.log(poly.name);
// Expected output: "Polygon"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Classes/constructor. Licence: CC BY-SA 2.5, code examples CC0.
