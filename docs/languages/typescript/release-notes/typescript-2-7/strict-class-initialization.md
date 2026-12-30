# Constant-named properties: Strict Class Initialization

TypeScript 2.7 introduces a new flag called [`strictPropertyInitialization`](/tsconfig#strictPropertyInitialization).
This flag performs checks to ensure that each instance property of a class gets initialized in the constructor body, or by a property initializer.
For example

```ts
class C {
  foo: number;
  bar = "hello";
  baz: boolean;
  //  ~~~
  //  Error! Property 'baz' has no initializer and is not definitely assigned in the
  //         constructor.

  constructor() {
    this.foo = 42;
  }
}
```

In the above, if we truly meant for `baz` to potentially be `undefined`, we should have declared it with the type `boolean | undefined`.

There are certain scenarios where properties can be initialized indirectly (perhaps by a helper method or dependency injection library), in which case you can use the new _definite assignment assertion modifiers_ for your properties (discussed below).

```ts
class C {
  foo!: number;
  // ^
  // Notice this '!' modifier.
  // This is the "definite assignment assertion"

  constructor() {
    this.initialize();
  }

  initialize() {
    this.foo = 0;
  }
}
```

Keep in mind that [`strictPropertyInitialization`](/tsconfig#strictPropertyInitialization) will be turned on along with other [`strict`](/tsconfig#strict) mode flags, which can impact your project.
You can set the [`strictPropertyInitialization`](/tsconfig#strictPropertyInitialization) setting to `false` in your `tsconfig.json`'s `compilerOptions`, or `--strictPropertyInitialization false` on the command line to turn off this checking.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.7.html. Licence: CC BY 4.0, code MIT.
