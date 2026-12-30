# Null- and undefined-aware types: Private and Protected Constructors

A class constructor may be marked `private` or `protected`.
A class with a private constructor cannot be instantiated outside the class body, and cannot be extended.
A class with a protected constructor cannot be instantiated outside the class body, but can be extended.

##### Example

```ts
class Singleton {
  private static instance: Singleton;

  private constructor() {}

  static getInstance() {
    if (!Singleton.instance) {
      Singleton.instance = new Singleton();
    }
    return Singleton.instance;
  }
}

let e = new Singleton(); // Error: constructor of 'Singleton' is private.
let v = Singleton.getInstance();
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.0.html. Licence: CC BY 4.0, code MIT.
