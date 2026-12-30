# Import Attributes: Checks for super Property Accesses on Instance Fields

In JavaScript, it's possible to access a declaration in a base class through the `super` keyword.

```js
class Base {
    someMethod() {
        console.log("Base method called!");
    }
}

class Derived extends Base {
    someMethod() {
        console.log("Derived method called!");
        super.someMethod();
    }
}

new Derived().someMethod();
// Prints:
//   Derived method called!
//   Base method called!
```

This is different from writing something like `this.someMethod()`, since that could invoke an overridden method.
This is a subtle distinction, made more subtle by the fact that often the two can be interchangeable if a declaration is never overridden at all.

```js
class Base {
    someMethod() {
        console.log("someMethod called!");
    }
}

class Derived extends Base {
    someOtherMethod() {
        // These act identically.
        this.someMethod();
        super.someMethod();
    }
}

new Derived().someOtherMethod();
// Prints:
//   someMethod called!
//   someMethod called!
```

The problem is using them interchangeably is that `super` only works on members declared on the prototype &mdash; *not* instance properties.
That means that if you wrote `super.someMethod()`, but `someMethod` was defined as a field, you'd get a runtime error!

```ts
class Base {
    someMethod = () => {
        console.log("someMethod called!");
    }
}

class Derived extends Base {
    someOtherMethod() {
        super.someMethod();
    }
}

new Derived().someOtherMethod();
// 💥
// Doesn't work because 'super.someMethod' is 'undefined'.
```

TypeScript 5.3 now more-closely inspects `super` property accesses/method calls to see if they correspond to class fields.
If they do, we'll now get a type-checking error.

[This check](https://github.com/microsoft/TypeScript/pull/54056) was contributed thanks to [Jack Works](https://github.com/Jack-Works)!

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
