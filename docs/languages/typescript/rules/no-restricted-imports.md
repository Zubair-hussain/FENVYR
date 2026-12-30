# no restricted imports

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/no-restricted-imports/** for documentation.

As of [ESLint v9.37.0](https://github.com/eslint/eslint/releases/tag/v9.37.0), the base [`eslint/no-restricted-imports`](https://eslint.org/docs/rules/no-restricted-imports) rule supports TypeScript import syntaxes (`import type`, inline `type` specifiers, and `import x = require(...)`).
There is no longer any need to use this extension rule.

It adds support for type import syntaxes:

- `import type X from "..."`
- `import { type X } from "..."`
- `import x = require("...")`

## Options

This rule adds the following options:

### `allowTypeImports`

Whether to allow type-only imports for a path.
Default: `false`.

You can specify this option for a specific path or pattern as follows:

```jsonc
{
  "rules": {
    "@typescript-eslint/no-restricted-imports": [
      "error",
      {
        "paths": [
          {
            "name": "import-foo",
            "message": "Please use import-bar instead.",
            "allowTypeImports": true,
          },
          {
            "name": "import-baz",
            "message": "Please use import-quux instead.",
            "allowTypeImports": true,
          },
        ],
      },
    ],
  },
}
```

Whether to allow [Type-Only Imports](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-8.html#type-only-imports-and-export).

Examples of code with the above config:

```ts

export { Foo } from 'import-foo';

export { Baz } from 'import-baz';
```

```ts

export type { Foo } from 'import-foo';

export type { Baz } from 'import-baz';
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-restricted-imports. Licence: MIT.
