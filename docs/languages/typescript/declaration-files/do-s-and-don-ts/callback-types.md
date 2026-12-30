# General Types: Callback Types

### Return Types of Callbacks

❌ **Don't** use the return type `any` for callbacks whose value will be ignored:

```ts
/* WRONG */
function fn(x: () => any) {
  x();
}
```

✅ **Do** use the return type `void` for callbacks whose value will be ignored:

```ts
/* OK */
function fn(x: () => void) {
  x();
}
```

❔ **Why:** Using `void` is safer because it prevents you from accidentally using the return value of `x` in an unchecked way:

```ts
function fn(x: () => void) {
  var k = x(); // oops! meant to do something else
  k.doSomething(); // error, but would be OK if the return type had been 'any'
}
```

### Optional Parameters in Callbacks

❌ **Don't** use optional parameters in callbacks unless you really mean it:

```ts
/* WRONG */
interface Fetcher {
  getObject(done: (data: unknown, elapsedTime?: number) => void): void;
}
```

This has a very specific meaning: the `done` callback might be invoked with 1 argument or might be invoked with 2 arguments.
The author probably intended to say that the callback might not care about the `elapsedTime` parameter,
but there's no need to make the parameter optional to accomplish this --
it's always legal to provide a callback that accepts fewer arguments.

✅ **Do** write callback parameters as non-optional:

```ts
/* OK */
interface Fetcher {
  getObject(done: (data: unknown, elapsedTime: number) => void): void;
}
```

### Overloads and Callbacks

❌ **Don't** write separate overloads that differ only on callback arity:

```ts
/* WRONG */
declare function beforeAll(action: () => void, timeout?: number): void;
declare function beforeAll(
  action: (done: DoneFn) => void,
  timeout?: number
): void;
```

✅ **Do** write a single overload using the maximum arity:

```ts
/* OK */
declare function beforeAll(
  action: (done: DoneFn) => void,
  timeout?: number
): void;
```

❔ **Why:** It's always legal for a callback to disregard a parameter, so there's no need for the shorter overload.
Providing a shorter callback first allows incorrectly-typed functions to be passed in because they match the first overload.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/Do's and Don'ts.html. Licence: CC BY 4.0, code MIT.
