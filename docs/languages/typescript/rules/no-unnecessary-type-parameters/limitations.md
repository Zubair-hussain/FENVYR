# no unnecessary type parameters: Limitations

Note that this rule allows any type parameter that is used multiple times, even if those uses are via a type argument.
For example, the following `T` is used multiple times by virtue of being in an `Array`, even though its name only appears once after declaration:

```ts
declare function createStateHistory<T>(): T[];
```

This is because the type parameter `T` relates multiple methods in `T[]` (`Array<T>`) together, making it used more than once.

Therefore, this rule won't report on type parameters used as a type argument.
This includes type arguments provided to global types such as `Array`, `Map`, and `Set` that have multiple methods and properties that can change values based on the type parameter.

On the other hand, readonly and fixed array-likes such as `readonly T[]`, `ReadonlyArray`, and tuples such as `[T]` are special cases that are specifically reported on when used as input types, or as `readonly` output types.
The following example will be reported because `T` is used only once as type argument for the `ReadonlyArray` global type:

```ts
declare function length<T>(array: ReadonlyArray<T>): number;
```

```ts
declare function length(array: ReadonlyArray<unknown>): number;
```

Similarly, a type parameter used in a contravariant position (such as a method or setter parameter) or in a non-`readonly`, non-`private` property of a class instance or function return type is allowed because it constrains how callers can pass values into the created instance or object:

```ts
declare class Logger<T> {
  log(level: T): void;
}

declare class Box<T> {
  value: T | undefined;
}
```

Conversely, a type parameter used only once in a `constructor` parameter or only in a covariant output position (such as a method return type, getter without a setter, or `readonly` property) is still reported.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-type-parameters. Licence: MIT.
