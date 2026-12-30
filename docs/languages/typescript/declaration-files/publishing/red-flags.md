# Publishing: Red flags

### `/// <reference path="..." />`

_Don't_ use `/// <reference path="..." />` in your declaration files.

```ts
/// <reference path="../typescript/lib/typescriptServices.d.ts" />
....
```

_Do_ use `/// <reference types="..." />` instead.

```ts
/// <reference types="typescript" />
....
```

Make sure to revisit the [Consuming dependencies](/docs/handbook/declaration-files/library-structures.html#consuming-dependencies) section for more information.

### Packaging dependent declarations

If your type definitions depend on another package:

- _Don't_ combine it with yours, keep each in their own file.
- _Don't_ copy the declarations in your package either.
- _Do_ depend on the npm type declaration package if it doesn't package its declaration files.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/Publishing.html. Licence: CC BY 4.0, code MIT.
