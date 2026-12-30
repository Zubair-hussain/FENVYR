# Preserved Narrowing in Closures Following Last Assignments: Support for require() calls in --moduleResolution bundler and --module preserve

TypeScript has a `moduleResolution` option called `bundler` that is meant to model the way modern bundlers figure out which file an import path refers to.
One of the limitations of the option is that it had to be paired with `--module esnext`, making it impossible to use the `import ... = require(...)` syntax.

```ts
// previously errored
import myModule = require("module/path");
```

That might not seem like a big deal if you're planning on just writing standard ECMAScript `import`s, but there's a difference when using a package with [conditional exports](https://nodejs.org/api/packages.html#conditional-exports).

In TypeScript 5.4, `require()` can now be used when setting the `module` setting to a new option called `preserve`.

Between `--module preserve` and `--moduleResolution bundler`, the two more accurately model what bundlers and runtimes like Bun will allow, and how they'll perform module lookups.
In fact, when using `--module preserve`, the `bundler` option will be implicitly set for `--moduleResolution` (along with `--esModuleInterop` and `--resolveJsonModule`)

```json5
{
    "compilerOptions": {
        "module": "preserve",
        // ^ also implies:
        // "moduleResolution": "bundler",
        // "esModuleInterop": true,
        // "resolveJsonModule": true,

        // ...
    }
}
```

Under `--module preserve`, an ECMAScript `import` will always be emitted as-is, and `import ... = require(...)` will be emitted as a `require()` call (though in practice you may not even use TypeScript for emit, since it's likely you'll be using a bundler for your code).
This holds true regardless of the file extension of the containing file.
So the output of this code:

```ts
import * as foo from "some-package/foo";
import bar = require("some-package/bar");
```

should look something like this:

```js
import * as foo from "some-package/foo";
var bar = require("some-package/bar");
```

What this also means is that the syntax you choose directs how [conditional exports](https://nodejs.org/api/packages.html#conditional-exports) are matched.
So in the above example, if the `package.json` of `some-package` looks like this:

```json5
{
  "name": "some-package",
  "version": "0.0.1",
  "exports": {
    "./foo": {
        "import": "./esm/foo-from-import.mjs",
        "require": "./cjs/foo-from-require.cjs"
    },
    "./bar": {
        "import": "./esm/bar-from-import.mjs",
        "require": "./cjs/bar-from-require.cjs"
    }
  }
}
```

TypeScript will resolve these paths to `[...]/some-package/esm/foo-from-import.mjs` and `[...]/some-package/cjs/bar-from-require.cjs`.

For more information, you can [read up on these new settings here](https://github.com/microsoft/TypeScript/pull/56785).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.4.html. Licence: CC BY 4.0, code MIT.
