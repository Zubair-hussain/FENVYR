# Variable Declaration: using declarations

`using` declarations are an upcoming feature for JavaScript that are part of the
[Stage 3 Explicit Resource Management](https://github.com/tc39/proposal-explicit-resource-management) proposal. A
`using` declaration is much like a `const` declaration, except that it couples the _lifetime_ of the value bound to the
declaration with the _scope_ of the variable.

When control exits the block containing a `using` declaration, the `[Symbol.dispose]()` method of the
declared value is executed, which allows that value to perform cleanup:

```ts
function f() {
  using x = new C();
  doSomethingWith(x);
} // `x[Symbol.dispose]()` is called
```

At runtime, this has an effect _roughly_ equivalent to the following:

```ts
function f() {
  const x = new C();
  try {
    doSomethingWith(x);
  }
  finally {
    x[Symbol.dispose]();
  }
}
```

`using` declarations are extremely useful for avoiding memory leaks when working with JavaScript objects that hold on to
native references like file handles

```ts
{
  using file = await openFile();
  file.write(text);
  doSomethingThatMayThrow();
} // `file` is disposed, even if an error is thrown
```

or scoped operations like tracing

```ts
function f() {
  using activity = new TraceActivity("f"); // traces entry into function
  // ...
} // traces exit of function

```

Unlike `var`, `let`, and `const`, `using` declarations do not support destructuring.

### `null` and `undefined`

It's important to note that the value can be `null` or `undefined`, in which case nothing is disposed at the end of the
block:

```ts
{
  using x = b ? new C() : null;
  // ...
}
```

which is _roughly_ equivalent to:

```ts
{
  const x = b ? new C() : null;
  try {
    // ...
  }
  finally {
    x?.[Symbol.dispose]();
  }
}
```

This allows you to conditionally acquire resources when declaring a `using` declaration without the need for complex
branching or repetition.

### Defining a disposable resource

You can indicate the classes or objects you produce are disposable by implementing the `Disposable` interface:

```ts
// from the default lib:
interface Disposable {
  [Symbol.dispose](): void;
}

// usage:
class TraceActivity implements Disposable {
  readonly name: string;
  constructor(name: string) {
    this.name = name;
    console.log(`Entering: ${name}`);
  }

  [Symbol.dispose](): void {
    console.log(`Exiting: ${name}`);
  }
}

function f() {
  using _activity = new TraceActivity("f");
  console.log("Hello world!");
}

f();
// prints:
//   Entering: f
//   Hello world!
//   Exiting: f
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Variable Declarations.html. Licence: CC BY 4.0, code MIT.
