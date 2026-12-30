# Function: prototype: Examples

### Changing the prototype of all instances by mutating the prototype property

```js
function Ctor() {}
const p1 = new Ctor();
const p2 = new Ctor();
Ctor.prototype.prop = 1;
console.log(p1.prop); // 1
console.log(p2.prop); // 1
```

### Adding a non-method property to a class's prototype property

[Class fields](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/Public_class_fields) add properties to each instance. Class methods declare _function_ properties on the prototype. However, there's no way to add a non-function property to the prototype. In case you want to share static data between all instances (for example, [`Error.prototype.name`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Error/name) is the same between all error instances), you can manually assign it on the `prototype` of a class.

```js
class Dog {
  constructor(name) {
    this.name = name;
  }
}

Dog.prototype.species = "dog";

console.log(new Dog("Jack").species); // "dog"
```

This can be made more ergonomic using [static initialization blocks](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/Static_initialization_blocks), which are called when the class is initialized.

```js
class Dog {
  static {
    Dog.prototype.species = "dog";
  }
  constructor(name) {
    this.name = name;
  }
}

console.log(new Dog("Jack").species); // "dog"
```

### The Function.prototype object

For legacy reasons, `Function.prototype` is also a `Function` object that returns `undefined` when called with any arguments. It has a `length` property of value `0` and a `name` property of value `""`. It cannot be constructed and has no `prototype` property.

```js
console.log(Function.prototype()); // undefined
console.log(Function.prototype.toString()); // function () { [native code] }
```

Other subclasses do not share this behavior—for example, `GeneratorFunction.prototype` is just a plain object that inherits from `Function.prototype` and is not callable. It still inherits `name` and `length` from `Function.prototype`, though.

```js
const GeneratorFunction = function* () {}.constructor;
GeneratorFunction.prototype(); // TypeError: GeneratorFunction.prototype is not a function
GeneratorFunction.prototype.toString(); // TypeError: Function.prototype.toString requires that 'this' be a Function
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Function/prototype. Licence: CC BY-SA 2.5, code examples CC0.
