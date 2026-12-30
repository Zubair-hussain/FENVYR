# Strict function types: Write-only references now flagged as unused

TypeScript 2.6 adds revised implementation the [`noUnusedLocals`](/tsconfig#noUnusedLocals) and [`noUnusedParameters`](/tsconfig#noUnusedParameters) [compiler options](/docs/handbook/compiler-options.html).
Declarations are only written to but never read from are now flagged as unused.

##### Example

Below both `n` and `m` will be marked as unused, because their values are never _read_. Previously TypeScript would only check whether their values were _referenced_.

```ts
function f(n: number) {
  n = 0;
}

class C {
  private m: number;
  constructor() {
    this.m = 0;
  }
}
```

Also functions that are only called within their own bodies are considered unused.

##### Example

```ts
function f() {
  f(); // Error: 'f' is declared but its value is never read
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.6.html. Licence: CC BY 4.0, code MIT.
