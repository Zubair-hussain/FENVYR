# strict void return: Examples

### Return type unsafety

Passing a value-returning function in a place expecting a `void`-returning function can be unsound.
TypeScript generally treats the `void` type as though it has the same runtime behavior as `undefined`,
so this pattern will cause a mismatch between the runtime behavior and the types.

```ts
// TypeScript errors on overtly wrong ways of populating the `void` type...
function returnsVoid(): void {
  return 1234; // TS Error:  Type 'number' is not assignable to type 'void'.
}

// ...but allows more subtle ones
const returnsVoid: () => void = () => 1234;

// Likewise, TypeScript errors on overtly wrong usages of `void` as a runtime value...
declare const v: void;
if (v) {
  // TS Error: An expression of type 'void' cannot be tested for truthiness.
  // ... do something
}

// ...but silently treats `void` as `undefined` in more subtle scenarios
declare const voidOrString: void | string;
if (voidOrString) {
  // voidOrString is narrowed to string in this branch, so this is allowed.
  console.log(voidOrString.toUpperCase());
}
```

Between these two behaviors, examples like the following will throw at runtime, despite not reporting a type error:

```ts
const getNothing: () => void = () => 2137;
const getString: () => string = () => 'Hello';
const maybeString = Math.random() > 0.1 ? getNothing() : getString();
if (maybeString) console.log(maybeString.toUpperCase()); // ❌ Crash if getNothing was called
```

```ts
const getNothing: () => void = () => {};
const getString: () => string = () => 'Hello';
const maybeString = Math.random() > 0.1 ? getNothing() : getString();
if (maybeString) console.log(maybeString.toUpperCase()); // ✅ No crash
```

### Unhandled returned promises

If a callback is meant to return void, values returned from functions are likely ignored.
Ignoring a returned Promise means any Promise rejection will be silently ignored
or crash the process depending on runtime.

```ts
declare function takesCallback(cb: () => void): void;

takesCallback(async () => {
  const response = await fetch('https://api.example.com/');
  const data = await response.json();
  console.log(data);
});
```

```ts
declare function takesCallback(cb: () => void): void;

takesCallback(() => {
  (async () => {
    const response = await fetch('https://api.example.com/');
    const data = await response.json();
    console.log(data);
  })().catch(console.error);
});
```

If you only care about promises,
you can use the [`no-misused-promises`](no-misused-promises.mdx) rule instead.

Use [`no-floating-promises`](no-floating-promises.mdx)
to also enforce error handling of non-awaited promises in statement positions.

### Ignored returned generators

If a generator is returned from a void function it won't even be started.

```ts
declare function takesCallback(cb: () => void): void;

takesCallback(function* () {
  console.log('Hello');
  yield;
  console.log('World');
});
```

```ts
declare function takesCallback(cb: () => void): void;

takesCallback(() => {
  function* gen() {
    console.log('Hello');
    yield;
    console.log('World');
  }
  for (const _ of gen());
});
```

### Accidental dead code

Returning a value from a void function often is an indication of incorrect assumptions about APIs.
Those incorrect assumptions can often lead to unnecessary code.

The following `forEach` loop is a common mistake: its author likely either meant to add `console.log` or meant to use `.map` instead.

```ts
['Kazik', 'Zenek'].forEach(name => `Hello, ${name}!`);
```

```ts
['Kazik', 'Zenek'].forEach(name => console.log(`Hello, ${name}!`));
```

### Void context from extended classes

This rule enforces class methods which override a void method to also be void.

```ts
class Foo {
  cb() {
    console.log('foo');
  }
}

class Bar extends Foo {
  cb() {
    super.cb();
    return 'bar';
  }
}
```

```ts
class Foo {
  cb() {
    console.log('foo');
  }
}

class Bar extends Foo {
  cb() {
    super.cb();
    console.log('bar');
  }
}
```

### Void context from implemented interfaces

This rule enforces class methods which implement a void method to also be void.

```ts
interface Foo {
  cb(): void;
}

class Bar implements Foo {
  cb() {
    return 'cb';
  }
}
```

```ts
interface Foo {
  cb(): void;
}

class Bar implements Foo {
  cb() {
    console.log('cb');
  }
}
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/strict-void-return. Licence: MIT.
