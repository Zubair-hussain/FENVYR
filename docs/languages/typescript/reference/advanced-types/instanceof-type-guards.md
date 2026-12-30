# Advanced Types: instanceof type guards

If you've read about `typeof` type guards and are familiar with the `instanceof` operator in JavaScript, you probably have some idea of what this section is about.

_`instanceof` type guards_ are a way of narrowing types using their constructor function.
For instance, let's borrow our industrial strength string-padder example from earlier:

```ts
interface Padder {
  getPaddingString(): string;
}

class SpaceRepeatingPadder implements Padder {
  constructor(private numSpaces: number) {}
  getPaddingString() {
    return Array(this.numSpaces + 1).join(" ");
  }
}

class StringPadder implements Padder {
  constructor(private value: string) {}
  getPaddingString() {
    return this.value;
  }
}

function getRandomPadder() {
  return Math.random() < 0.5
    ? new SpaceRepeatingPadder(4)
    : new StringPadder("  ");
}

let padder: Padder = getRandomPadder();
//       ^?

if (padder instanceof SpaceRepeatingPadder) {
  padder;
  //   ^?
}
if (padder instanceof StringPadder) {
  padder;
  //   ^?
}
```

The right side of the `instanceof` needs to be a constructor function, and TypeScript will narrow down to:

1. the type of the function's `prototype` property if its type is not `any`
2. the union of types returned by that type's construct signatures

in that order.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Advanced Types.html. Licence: CC BY 4.0, code MIT.
