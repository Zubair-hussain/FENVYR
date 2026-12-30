# Classes: Generic Classes

Classes, much like interfaces, can be generic.
When a generic class is instantiated with `new`, its type parameters are inferred the same way as in a function call:

```ts
class Box<Type> {
  contents: Type;
  constructor(value: Type) {
    this.contents = value;
  }
}

const b = new Box("hello!");
//    ^?
```

Classes can use generic constraints and defaults the same way as interfaces.

### Type Parameters in Static Members

This code isn't legal, and it may not be obvious why:

```ts
// @errors: 2302
class Box<Type> {
  static defaultValue: Type;
}
```

Remember that types are always fully erased!
At runtime, there's only _one_ `Box.defaultValue` property slot.
This means that setting `Box<string>.defaultValue` (if that were possible) would _also_ change `Box<number>.defaultValue` - not good.
The `static` members of a generic class can never refer to the class's type parameters.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Classes.html. Licence: CC BY 4.0, code MIT.
