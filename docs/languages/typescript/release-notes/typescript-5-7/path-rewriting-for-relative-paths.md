# Checks for Never-Initialized Variables: Path Rewriting for Relative Paths

There are several tools and runtimes that allow you to run TypeScript code "in-place", meaning they do not require a build step which generates output JavaScript files.
For example, ts-node, tsx, Deno, and Bun all support running `.ts` files directly.
More recently, Node.js has been investigating such support with `--experimental-strip-types` (soon to be unflagged!) and  `--experimental-transform-types`.
This is extremely convenient because it allows us to iterate faster without worrying about re-running a build task.

There is some complexity to be aware of when using these modes though.
To be maximally compatible with all these tools, a TypeScript file that's imported "in-place" **must** be imported with the appropriate TypeScript extension at runtime.
For example, to import a file called `foo.ts`, we have to write the following in Node's new experimental support:

```ts
// main.ts

import * as foo from "./foo.ts"; // <- we need foo.ts here, not foo.js
```

Typically, TypeScript would issue an error if we did this, because it expects us to import *the output file*.
Because some tools do allow `.ts` imports, TypeScript has supported this import style with an option called `--allowImportingTsExtensions` for a while now.
This works fine, but what happens if we need to actually generate `.js` files out of these `.ts` files?
This is a requirement for library authors who will need to be able to distribute just `.js` files, but up until now TypeScript has avoided rewriting any paths.

To support this scenario, we've added a new compiler option called `--rewriteRelativeImportExtensions`.
When an import path is *relative* (starts with `./` or `../`), ends in a TypeScript extension (`.ts`, `.tsx`, `.mts`, `.cts`), and is a non-declaration file, the compiler will rewrite the path to the corresponding JavaScript extension (`.js`, `.jsx`, `.mjs`, `.cjs`).

```ts
// Under --rewriteRelativeImportExtensions...

// these will be rewritten.
import * as foo from "./foo.ts";
import * as bar from "../someFolder/bar.mts";

// these will NOT be rewritten in any way.
import * as a from "./foo";
import * as b from "some-package/file.ts";
import * as c from "@some-scope/some-package/file.ts";
import * as d from "#/file.ts";
import * as e from "./file.js";
```

This allows us to write TypeScript code that can be run in-place and then compiled into JavaScript when we're ready.

Now, we noted that TypeScript generally avoided rewriting paths.
There are several reasons for this, but the most obvious one is dynamic imports.
If a developer writes the following, it's not trivial to handle the path that `import` receives.
In fact, it's impossible to override the behavior of `import` within any dependencies.

```ts
function getPath() {
    if (Math.random() < 0.5) {
        return "./foo.ts";
    }
    else {
        return "./foo.js";
    }
}

let myImport = await import(getPath());
```

Another issue is that (as we saw above) only *relative* paths are rewritten, and they are written "naively".
This means that any path that relies on TypeScript's `baseUrl` and `paths` will not get rewritten:

```json5
// tsconfig.json

{
    "compilerOptions": {
        "module": "nodenext",
        // ...
        "paths": {
            "@/*": ["./src/*"]
        }
    }
}
```

```ts
// Won't be transformed, won't work.
import * as utilities from "@/utilities.ts";
```

Nor will any path that might resolve through the [`exports`](https://nodejs.org/api/packages.html#exports) and [`imports`](https://nodejs.org/api/packages.html#imports) fields of a `package.json`.

```json5
// package.json
{
    "name": "my-package",
    "imports": {
        "#root/*": "./dist/*"
    }
}
```

```ts
// Won't be transformed, won't work.
import * as utilities from "#root/utilities.ts";
```

As a result, if you've been using a workspace-style layout with multiple packages referencing each other, you might need to use [conditional exports](https://nodejs.org/api/packages.html#conditional-exports) with [scoped custom conditions](https://nodejs.org/api/packages.html#resolving-user-conditions) to make this work:

```json5
// my-package/package.json

{
    "name": "my-package",
    "exports": {
        ".": {
            "@my-package/development": "./src/index.ts",
            "import": "./lib/index.js"
        },
        "./*": {
            "@my-package/development": "./src/*.ts",
            "import": "./lib/*.js"
        }
    }
}
```

Any time you want to import the `.ts` files, you can run it with `node --conditions=@my-package/development`.

Note the "namespace" or "scope" we used for the condition `@my-package/development`.
This is a bit of a makeshift solution to avoid conflicts from dependencies that might also use the `development` condition.
If everyone ships a `development` in their package, then resolution may try to resolve to a `.ts` file which will not necessarily work.
This idea is similar to what's described in Colin McDonnell's essay *[Live types in a TypeScript monorepo](https://colinhacks.com/essays/live-types-typescript-monorepo#:~:text=custom%20conditions)*, along with [tshy's guidance for loading from source](https://github.com/isaacs/tshy#loading-from-source).

For more specifics on how this feature works, [read up on the change here](https://github.com/microsoft/TypeScript/pull/59767).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.7.html. Licence: CC BY 4.0, code MIT.
