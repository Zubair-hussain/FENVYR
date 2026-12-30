# Smarter Type Alias Preservation: abstract Construct Signatures

TypeScript allows us to mark a class as _abstract_.
This tells TypeScript that the class is only meant to be extended from, and that certain members need to be filled in by any subclass to actually create an instance.

```ts
// @errors: 2511
abstract class Shape {
  abstract getArea(): number;
}

new Shape();

class Square extends Shape {
  #sideLength: number;

  constructor(sideLength: number) {
    super();
    this.#sideLength = sideLength;
  }

  getArea() {
    return this.#sideLength ** 2;
  }
}

// Works fine.
new Square(42);
```

To make sure this restriction in `new`-ing up `abstract` classes is consistently applied, you can't assign an `abstract` class to anything that expects a construct signature.

```ts
// @errors: 2322
abstract class Shape {
  abstract getArea(): number;
}
// ---cut---
interface HasArea {
  getArea(): number;
}

let Ctor: new () => HasArea = Shape;
```

This does the right thing in case we intend to run code like `new Ctor`, but it's overly-restrictive in case we want to write a subclass of `Ctor`.

```ts
// @errors: 2345
abstract class Shape {
  abstract getArea(): number;
}

interface HasArea {
  getArea(): number;
}

function makeSubclassWithArea(Ctor: new () => HasArea) {
  return class extends Ctor {
    getArea() {
      return 42
    }
  };
}

let MyShape = makeSubclassWithArea(Shape);
```

It also doesn't work well with built-in helper types like `InstanceType`.

```ts
// @errors: 2344
abstract class Shape {
  abstract getArea(): number;
}
// ---cut---
type MyInstance = InstanceType<typeof Shape>;
```

That's why TypeScript 4.2 allows you to specify an `abstract` modifier on constructor signatures.

```ts
abstract class Shape {
  abstract getArea(): number;
}
// ---cut---
interface HasArea {
    getArea(): number;
}

// Works!
let Ctor: abstract new () => HasArea = Shape;
```

Adding the `abstract` modifier to a construct signature signals that you can pass in `abstract` constructors.
It doesn't stop you from passing in other classes/constructor functions that are "concrete" - it really just signals that there's no intent to run the constructor directly, so it's safe to pass in either class type.

This feature allows us to write _mixin factories_ in a way that supports abstract classes.
For example, in the following code snippet, we're able to use the mixin function `withStyles` with the `abstract` class `SuperClass`.

```ts
abstract class SuperClass {
    abstract someMethod(): void;
    badda() {}
}

type AbstractConstructor<T> = abstract new (...args: any[]) => T

function withStyles<T extends AbstractConstructor<object>>(Ctor: T) {
    abstract class StyledClass extends Ctor {
        getStyles() {
            // ...
        }
    }
    return StyledClass;
}

class SubClass extends withStyles(SuperClass) {
    someMethod() {
        this.someMethod()
    }
}
```

Note that `withStyles` is demonstrating a specific rule, where a class (like `StyledClass`) that extends a value that's generic and bounded by an abstract constructor (like `Ctor`) has to also be declared `abstract`.
This is because there's no way to know if a class with _more_ abstract members was passed in, and so it's impossible to know whether the subclass implements all the abstract members.

You can read up more on abstract construct signatures [on its pull request](https://github.com/microsoft/TypeScript/pull/36392).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.2.html. Licence: CC BY 4.0, code MIT.
