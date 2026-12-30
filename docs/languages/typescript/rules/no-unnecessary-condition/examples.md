# no unnecessary condition: Examples

```ts
function head<T>(items: T[]) {
  // items can never be nullable, so this is unnecessary
  if (items) {
    return items[0].toUpperCase();
  }
}

function foo(arg: 'bar' | 'baz') {
  // arg is never nullable or empty string, so this is unnecessary
  if (arg) {
  }
}

function bar<T>(arg: string) {
  // arg can never be nullish, so ?. is unnecessary
  return arg?.length;
}

// Checks array predicate return types, where possible
[
  [1, 2],
  [3, 4],
].filter(t => t); // number[] is always truthy

function baz(arg: string | undefined, flag: boolean) {
  // arg is only nullish when it is undefined, so `?? undefined` changes nothing
  const value = arg ?? undefined;
  // flag is only falsy when it is false, so `|| false` changes nothing
  const enabled = flag || false;
}
```

```ts
function head<T>(items: T[]) {
  // Necessary, since items.length might be 0
  if (items.length) {
    return items[0].toUpperCase();
  }
}

function foo(arg: string) {
  // Necessary, since arg might be ''.
  if (arg) {
  }
}

function bar(arg?: string | null) {
  // Necessary, since arg might be nullish
  return arg?.length;
}

[0, 1, 2, 3].filter(t => t); // number can be truthy or falsy

function baz(arg: string | null | undefined, count: number) {
  // Necessary, since arg might be null
  const value = arg ?? undefined;
  // Necessary, since count might be NaN or -0
  const total = count || 0;
}
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-condition. Licence: MIT.
