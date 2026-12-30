# prefer promise reject errors

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/prefer-promise-reject-errors/** for documentation.

It uses type information to enforce that `Promise`s are only rejected with `Error` objects.

## Examples

```ts
Promise.reject('error');

const err = new Error();
Promise.reject('an ' + err);

new Promise((resolve, reject) => reject('error'));

new Promise((resolve, reject) => {
  const err = new Error();
  reject('an ' + err);
});
```

```ts
Promise.reject(new Error());

class CustomError extends Error {
  // ...
}
Promise.reject(new CustomError());

new Promise((resolve, reject) => reject(new Error()));

new Promise((resolve, reject) => {
  class CustomError extends Error {
    // ...
  }
  return reject(new CustomError());
});
```

## Options

This rule adds the following options:

```ts
interface Options {
  /**
   * Type specifiers that can be used as Promise rejection reasons.
   */
  allow?: (
    | {
        from: 'file';
        includeDerived?: boolean;
        name: string[] | string;
        path?: string;
      }
    | {
        from: 'lib';
        includeDerived?: boolean;
        name: string[] | string;
      }
    | {
        from: 'package';
        includeDerived?: boolean;
        name: string[] | string;
        package: string;
      }
    | string
  )[];

  /**
   * Whether to always allow throwing values typed as `any`.
   */
  allowThrowingAny?: boolean;

  /**
   * Whether to always allow throwing values typed as `unknown`.
   */
  allowThrowingUnknown?: boolean;
}

const defaultOptions: Options = {
  allow: [],
  allowThrowingAny: false,
  allowThrowingUnknown: false,
};
```

### `allow`

This option takes the shared [`TypeOrValueSpecifier` format](/packages/type-utils/type-or-value-specifier).
It can be useful for rejecting with error types defined by libraries that do not extend `Error`.

Examples of code for this rule with:

```jsonc
{
  "allow": [{ "from": "file", "name": "CustomError" }],
}
```

```ts
class CustomError /* does NOT extend Error */ {
  // ...
}

Promise.reject(new CustomError());
```

### `allowThrowingAny`

Examples of **correct** code with `{ allowThrowingAny: true }`:

```ts
declare const value: any;

Promise.reject(value);
```

### `allowThrowingUnknown`

Examples of **correct** code with `{ allowThrowingUnknown: true }`:

```ts
declare const value: unknown;

Promise.reject(value);
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/prefer-promise-reject-errors. Licence: MIT.
