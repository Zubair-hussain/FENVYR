# Triple-Slash Directives: preserve="true"

Triple-slash directives can be marked with `preserve="true"` to prevent the compiler from removing them from the output.

For example, these will be erased in the output:

```ts
/// <reference path="..." />
/// <reference types="..." />
/// <reference lib="..." />
```

But these will be preserved:

```ts
/// <reference path="..." preserve="true" />
/// <reference types="..." preserve="true" />
/// <reference lib="..." preserve="true" />
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Triple-Slash Directives.html. Licence: CC BY 4.0, code MIT.
