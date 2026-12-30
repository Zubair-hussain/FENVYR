# no-restricted-imports: Known Limitations

TypeScript [`import = require()` syntax](https://www.typescriptlang.org/docs/handbook/2/modules.html#es-module-syntax-with-commonjs-behavior) is valid and the rule can recognize and lint such instances, but with certain limitations.

You can only fully restrict these imports, you cannot restrict them based on specific import names like `importNames`, `allowImportNames`, `importNamePattern`, or `allowImportNamePattern` options.

Examples of **incorrect** code for TypeScript import equals declarations:

```ts
/*eslint no-restricted-imports: ["error", "disallowed-import"]*/

import foo = require("disallowed-import");
```

```ts
/*eslint no-restricted-imports: ["error", {
  "paths": [{ "name": "disallowed-import" }]
}]*/

import foo = require("disallowed-import");
```

**Note:** Import name restrictions do not apply to TypeScript import equals declarations. The following configuration will not restrict the import equals declaration:

```ts
/*eslint no-restricted-imports: ["error", {
  "paths": [{
    "name": "foo",
    "importNames": ["foo"]
  }]
}]*/

// This import equals declaration will NOT be restricted
// even though it imports the entire module
import foo = require("foo");
```

---
Source: ESLint, https://eslint.org/docs/latest/rules/no-restricted-imports. Licence: MIT.
