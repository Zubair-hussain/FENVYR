# no misused promises: Options

### `checksConditionals`

If you don't want to check conditionals, you can configure the rule with `"checksConditionals": false`:

```json
{
  "@typescript-eslint/no-misused-promises": [
    "error",
    {
      "checksConditionals": false
    }
  ]
}
```

Doing so prevents the rule from looking at code like `if (somePromise)`.

The following sub-options are supported:

#### `flagUnions`

Provides detailed configuration for how union types containing Promise-like types are checked in conditional expressions.

Defaults to `'none'` when `checkConditionals` is `true`.

##### `'all'`

Reports all union types containing Promise-like types.

```ts
declare function unionFn(): Promise<boolean> | boolean;
if (unionFn()) {
  // Do something
}

declare function genericFn<T>(arg: T): Promise<T> | string;
if (genericFn(false)) {
  // Do something
}
```

```ts
declare function unionFn(): Promise<boolean> | boolean;
if (await unionFn()) {
  // Do something
}

declare function genericFn<T>(arg: T): Promise<T> | string;
if (await genericFn(false)) {
  // Do something
}
```

##### `'strict'`

Reports only when a union contains a Promise-like type whose awaited type exactly matches the other union constituents.

```ts
declare function unionFn(): Promise<boolean> | boolean;
if (unionFn()) {
  // Do something
}

type MyBox<T> = { value: T };
type PromiseBox<T> = { value: T };

// These types are structurally identical.
declare function structuralFn(): Promise<PromiseBox<number>> | MyBox<number>;
if (structuralFn()) {
  // Do something
}
```

```ts
declare function unionFn(): Promise<boolean> | boolean;
if (await unionFn()) {
  // Do something
}

type MyBox<T> = { value: T };
type PromiseBox<T> = { value: T };

// These types are structurally identical.
declare function structuralFn(): Promise<PromiseBox<number>> | MyBox<number>;
if (await structuralFn()) {
  // Do something
}
```

##### `'none'`

Does not report errors for union types containing Promise-like types.

### `checksVoidReturn`

Likewise, if you don't want to check functions that return promises where a void return is
expected, your configuration will look like this:

```json
{
  "@typescript-eslint/no-misused-promises": [
    "error",
    {
      "checksVoidReturn": false
    }
  ]
}
```

You can disable selective parts of the `checksVoidReturn` option by providing an object that disables specific checks. For example, if you don't mind that passing a `() => Promise<void>` to a `() => void` parameter or JSX attribute can lead to a floating unhandled Promise:

```json
{
  "@typescript-eslint/no-misused-promises": [
    "error",
    {
      "checksVoidReturn": {
        "arguments": false,
        "attributes": false
      }
    }
  ]
}
```

The following sub-options are supported:

#### `arguments`

Disables checking an asynchronous function passed as argument where the parameter type expects a function that returns `void`.

#### `attributes`

Disables checking an asynchronous function passed as a JSX attribute expected to be a function that returns `void`.

#### `inheritedMethods`

Disables checking an asynchronous method in a type that extends or implements another type expecting that method to return `void`.

For now, `no-misused-promises` only checks named methods against named members of extended/implemented types, and index signatures against index signatures with compatible keys. Call and construct signatures are ignored: call signatures are not required in TypeScript to be consistent with one another, and construct signatures cannot be `async` in the first place.

#### `properties`

Disables checking an asynchronous function passed as an object property expected to be a function that returns `void`.

#### `returns`

Disables checking an asynchronous function returned in a function whose return type is a function that returns `void`.

#### `variables`

Disables checking an asynchronous function used as a variable whose return type is a function that returns `void`.

### `checksSpreads`

If you don't want to check object spreads, you can add this configuration:

```json
{
  "@typescript-eslint/no-misused-promises": [
    "error",
    {
      "checksSpreads": false
    }
  ]
}
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-misused-promises. Licence: MIT.
