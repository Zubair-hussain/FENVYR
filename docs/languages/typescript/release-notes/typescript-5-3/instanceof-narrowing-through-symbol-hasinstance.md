# Import Attributes: instanceof Narrowing Through Symbol.hasInstance

A slightly esoteric feature of JavaScript is that it is possible to override the behavior of the `instanceof` operator.
To do so, the value on the right side of the `instanceof` operator needs to have a specific method named by `Symbol.hasInstance`.

```js
class Weirdo {
    static [Symbol.hasInstance](testedValue) {
        // wait, what?
        return testedValue === undefined;
    }
}

// false
console.log(new Thing() instanceof Weirdo);

// true
console.log(undefined instanceof Weirdo);
```

To better model this behavior in `instanceof`, TypeScript now checks if such a `[Symbol.hasInstance]` method exists and is declared as a type predicate function.
If it does, the tested value on the left side of the `instanceof` operator will be narrowed appropriately by that type predicate.

```ts
interface PointLike {
    x: number;
    y: number;
}

class Point implements PointLike {
    x: number;
    y: number;

    constructor(x: number, y: number) {
        this.x = x;
        this.y = y;
    }

    distanceFromOrigin() {
        return Math.sqrt(this.x ** 2 + this.y ** 2);
    }

    static [Symbol.hasInstance](val: unknown): val is PointLike {
        return !!val && typeof val === "object" &&
            "x" in val && "y" in val &&
            typeof val.x === "number" &&
            typeof val.y === "number";
    }
}

function f(value: unknown) {
    if (value instanceof Point) {
        // Can access both of these - correct!
        value.x;
        value.y;

        // Can't access this - we have a 'PointLike',
        // but we don't *actually* have a 'Point'.
        value.distanceFromOrigin();
    }
}
```

As you can see in this example, `Point` defines its own `[Symbol.hasInstance]` method.
It actually acts as a custom type guard over a separate type called `PointLike`.
In the function `f`, we were able to narrow `value` down to a `PointLike` with `instanceof`, but *not* a `Point`.
That means that we can access the properties `x` and `y`, but not the method `distanceFromOrigin`.

For more information, you can [read up on this change here](https://github.com/microsoft/TypeScript/pull/55052).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
