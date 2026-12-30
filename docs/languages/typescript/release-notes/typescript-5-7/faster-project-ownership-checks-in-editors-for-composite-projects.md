# Checks for Never-Initialized Variables: Faster Project Ownership Checks in Editors for Composite Projects

Imagine a large codebase with the following structure:

```
packages
├── graphics/
│   ├── tsconfig.json
│   └── src/
│       └── ...
├── sound/
│   ├── tsconfig.json
│   └── src/
│       └── ...
├── networking/
│   ├── tsconfig.json
│   └── src/
│       └── ...
├── input/
│   ├── tsconfig.json
│   └── src/
│       └── ...
└── app/
    ├── tsconfig.json
    ├── some-script.js
    └── src/
        └── ...
```

Each directory in `packages` is a separate TypeScript project, and the `app` directory is the main project that depends on all the other projects.

```json5
// app/tsconfig.json
{
    "compilerOptions": {
        // ...
    },
    "include": ["src"],
    "references": [
        { "path": "../graphics/tsconfig.json" },
        { "path": "../sound/tsconfig.json" },
        { "path": "../networking/tsconfig.json" },
        { "path": "../input/tsconfig.json" }
    ]
}
```

Now notice we have the file `some-script.js` in the `app` directory.
When we open `some-script.js` in the editor, the TypeScript language service (which also handles the editor experience for JavaScript files!) has to figure out which project the file belongs to so it can apply the right settings.

In this case, the nearest `tsconfig.json` does *not* include `some-script.js`, but TypeScript will proceed to ask "could one of the projects *referenced* by `app/tsconfig.json` include `some-script.js`?".
To do so, TypeScript would previously load up each project, one-by-one, and stop as soon as it found a project which contained `some-script.js`.
Even if `some-script.js` isn't included in the root set of files, TypeScript would still parse all the files within a project because some of the root set of files can still *transitively* reference `some-script.js`.

What we found over time was that this behavior caused extreme and unpredictable behavior in larger codebases.
Developers would open up stray script files and find themselves waiting for their entire codebase to be opened up.

Thankfully, every project that can be referenced by another (non-workspace) project must enable a flag called `composite`, which enforces a rule that all input source files must be known up-front.
So when probing a `composite` project, TypeScript 5.7 will only check if a file belongs to the *root set of files* of that project.
This should avoid this common worst-case behavior.

For more information, [see the change here](https://github.com/microsoft/TypeScript/pull/59688).

### Validated JSON Imports in `--module nodenext`

When importing from a `.json` file under `--module nodenext`, TypeScript will now enforce certain rules to prevent runtime errors.

For one, an import attribute containing `type: "json"` needs to be present for any JSON file import.

```ts
import myConfig from "./myConfig.json";
//                   ~~~~~~~~~~~~~~~~~
// ❌ error: Importing a JSON file into an ECMAScript module requires a 'type: "json"' import attribute when 'module' is set to 'NodeNext'.

import myConfig from "./myConfig.json" with { type: "json" };
//                                          ^^^^^^^^^^^^^^^^
// ✅ This is fine because we provided `type: "json"`
```

On top of this validation, TypeScript will not generate "named" exports, and the contents of a JSON import will only be accessible via a default.

```ts
// ✅ This is okay:
import myConfigA from "./myConfig.json" with { type: "json" };
let version = myConfigA.version;

///////////

import * as myConfigB from "./myConfig.json" with { type: "json" };

// ❌ This is not:
let version = myConfig.version;

// ✅ This is okay:
let version = myConfig.default.version;
```

[See here](https://github.com/microsoft/TypeScript/pull/60019) for more information on this change.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.7.html. Licence: CC BY 4.0, code MIT.
