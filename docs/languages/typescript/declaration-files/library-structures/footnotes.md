# Library Structures: Footnotes

### Preventing Name Conflicts

Note that it's possible to define many types in the global scope when writing a global declaration file.
We strongly discourage this as it leads to possible unresolvable name conflicts when many declaration files are in a project.

A simple rule to follow is to only declare types _namespaced_ by whatever global variable the library defines.
For example, if the library defines the global value 'cats', you should write

```ts
declare namespace cats {
  interface KittySettings {}
}
```

But _not_

```ts
// at top-level
interface CatsKittySettings {}
```

This guidance also ensures that the library can be transitioned to UMD without breaking declaration file users.

### The Impact of ES6 on Module Call Signatures

Many popular libraries, such as Express, expose themselves as a callable function when imported.
For example, the typical Express usage looks like this:

```ts
import exp = require("express");
var app = exp();
```

In ES6-compliant module loaders, the top-level object (here imported as `exp`) can only have properties;
the top-level module object can _never_ be callable.

The most common solution here is to define a `default` export for a callable/constructable object;
module loaders commonly detect this situation automatically and replace the top-level object with the `default` export.
TypeScript can handle this for you, if you have [`"esModuleInterop": true`](/tsconfig/#esModuleInterop) in your tsconfig.json.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/Library Structures.html. Licence: CC BY 4.0, code MIT.
