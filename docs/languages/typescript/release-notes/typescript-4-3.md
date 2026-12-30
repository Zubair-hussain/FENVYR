# Separate Write Types on Properties

In JavaScript, it's pretty common for APIs to convert values that are passed in before storing them.
This often happens with getters and setters too.
For example, let's imagine we've got a class with a setter that always converts a value into a `number` before saving it in a private field.

```js
class Thing {
  #size = 0;

  get size() {
    return this.#size;
  }
  set size(value) {
    let num = Number(value);

    // Don't allow NaN and stuff.
    if (!Number.isFinite(num)) {
      this.#size = 0;
      return;
    }

    this.#size = num;
  }
}
```

How would we type this JavaScript code in TypeScript?
Well, technically we don't have to do anything special here - TypeScript can look at this with no explicit types and can figure out that `size` is a number.

The problem is that `size` allows you to assign more than just `number`s to it.
We could get around this by saying that `size` has the type `unknown` or `any` like in this snippet:

```ts
class Thing {
  // ...
  get size(): unknown {
    return this.#size;
  }
}
```

But that's no good - `unknown` forces people reading `size` to do a type assertion, and `any` won't catch any mistakes.
If we really want to model APIs that convert values, previous versions of TypeScript forced us to pick between being precise (which makes reading values easier, and writing harder) and being permissive (which makes writing values easier, and reading harder).

That's why TypeScript 4.3 allows you to specify types for reading and writing to properties.

```ts
class Thing {
  #size = 0;

  get size(): number {
    return this.#size;
  }

  set size(value: string | number | boolean) {
    let num = Number(value);

    // Don't allow NaN and stuff.
    if (!Number.isFinite(num)) {
      this.#size = 0;
      return;
    }

    this.#size = num;
  }
}
```

In the above example, our `set` accessor takes a broader set of types (`string`s, `boolean`s, and `number`s), but our `get` accessor always guarantees it will be a `number`.
Now we can finally assign other types to these properties with no errors!

```ts
class Thing {
  #size = 0;

  get size(): number {
    return this.#size;
  }

  set size(value: string | number | boolean) {
    let num = Number(value);

    // Don't allow NaN and stuff.
    if (!Number.isFinite(num)) {
      this.#size = 0;
      return;
    }

    this.#size = num;
  }
}
// ---cut---
let thing = new Thing();

// Assigning other types to `thing.size` works!
thing.size = "hello";
thing.size = true;
thing.size = 42;

// Reading `thing.size` always produces a number!
let mySize: number = thing.size;
```

When considering how two properties with the same name relate to each other, TypeScript will only use the "reading" type (e.g. the type on the `get` accessor above).
"Writing" types are only considered when directly writing to a property.

Keep in mind, this isn't a pattern that's limited to classes.
You can write getters and setters with different types in object literals.

```ts
function makeThing(): Thing {
  let size = 0;
  return {
    get size(): number {
      return size;
    },
    set size(value: string | number | boolean) {
      let num = Number(value);

      // Don't allow NaN and stuff.
      if (!Number.isFinite(num)) {
        size = 0;
        return;
      }

      size = num;
    },
  };
}
```

In fact, we've added syntax to interfaces/object types to support different reading/writing types on properties.

```ts
// Now valid!
interface Thing {
    get size(): number
    set size(value: number | string | boolean);
}
```

One limitation of using different types for reading and writing properties is that the type for reading a property has to be assignable to the type that you're writing.
In other words, the getter type has to be assignable to the setter.
This ensures some level of consistency, so that a property is always assignable to itself.

For more information on this feature, take a look at [the implementing pull request](https://github.com/microsoft/TypeScript/pull/42425).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.3.html. Licence: CC BY 4.0, code MIT.
