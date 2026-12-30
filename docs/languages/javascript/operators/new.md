# new

The **`new`** operator lets developers create an instance of a user-defined object type or of one of the built-in object types that has a constructor function.

```js
function Car(make, model, year) {
  this.make = make;
  this.model = model;
  this.year = year;
}

const car1 = new Car("Eagle", "Talon TSi", 1993);

console.log(car1.make);
// Expected output: "Eagle"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/new. Licence: CC BY-SA 2.5, code examples CC0.
