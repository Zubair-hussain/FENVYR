# Modules across platforms: Using modules in Node.js

Node.js supports both ESM and CommonJS modules. When it attempts to execute a file, it must first decide if the file is CJS or ESM. For backwards compatibility, without any contextual cues, Node.js defaults to CJS (unless the file contains ESM-specific syntax like `import`/`export`, in which case it switches to ESM). To explicitly mark a file as ESM, use the `.mjs` extension, or use `.js` with `"type": "module"` in the nearest parent `package.json` file:

```json
{
  "type": "module"
}
```

To explicitly mark a file as CJS, use the `.cjs` extension, or use `"type": "commonjs"` in the nearest parent `package.json` file.

For example, create these two files in the same directory as `package.json` (which contains `"type": "module"`):

```js
// -- square.js --
export const area = (side) => side ** 2;
```

```js
// -- main.js --
import { area } from "./square.js";

console.log(area(4)); // 16
```

Run the entry module with `node main.js`. Node.js loads these files directly from the file system; no HTML page or HTTP server is needed.

Node ESM does not expose the CJS module-scoped variables: `__dirname`, `__filename`, `exports`, `module`, `require`. While you probably don't need `exports` and `module` because you have the `export` declarations, you might find `__dirname` and `__filename` useful for getting the path of the current module and `require` for synchronously loading a dependency when not at the top level. [`import.meta`](https://nodejs.org/api/esm.html#importmeta) largely replaces `__dirname` and `__filename`, with Node-specific properties like `import.meta.dirname` and `import.meta.filename`. If you want to synchronously load dependencies, Node also provides the [`createRequire`](https://nodejs.org/api/module.html#modulecreaterequirefilename) function to restore the `require` function within this module's context.

Node has different resolution logic for ESM and CJS module specifiers. Its ESM implementation is more consistent with [that of browsers](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web#module_specifiers_on_the_web), which means you must keep the file extensions like `"./square.js"` instead of `"./square"`. To be compatible with the existing ecosystem, Node.js still resolves bare names to installed packages in `node_modules`. It provides built-in modules through the `node:` protocol.

```js
import { readFile } from "node:fs/promises"; // Import from built-in module
import _ from "lodash"; // Import from package in node_modules

const text = await readFile(new URL("./data.txt", import.meta.url), "utf8");
const wordCounts = _.countBy(_.words(text));
```

Whether the ESM or CJS specifier resolution rules are used depends on the importing method, not the target module. You use CJS module specifiers with `require` (including ones created by `createRequire` in ES modules) and ESM ones with `import` (including dynamic imports in CJS modules).

Node specifier resolution offers some more features, like import aliases using `"imports"` in `package.json`. See [Node.js's ES module documentation](https://nodejs.org/api/esm.html) for its loading rules and APIs.

### ESM/CJS interop

In Node.js, an ES module can import a CJS module, which loads the `module.exports` value as the default export:

```js
// -- main.mjs --
import square from "./square.cjs";

console.log(square.area(4)); // 16
```

Conversely, CommonJS code can use asynchronous [`import()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import) to load ES modules. Node.js also supports [`require()` of synchronous ES module graphs](https://nodejs.org/api/modules.html#loading-ecmascript-modules-using-require):

```js
const square = require("./square.mjs");
// Assuming square.mjs and its dependencies do not use top-level await

console.log(square.area(4));

import("./module-with-top-level-await.mjs").then((mod) => {
  mod.foo();
});
```

The only restriction is that `require()` cannot load a graph that uses [top-level `await`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules#top-level_await):

```js
const mod = require("./module-with-top-level-await.mjs");
// Error [ERR_REQUIRE_ASYNC_MODULE]: require() cannot be used on an ESM graph with top-level await. Use import() instead.
```

Many CJS packages are expected to export individual names, like this:

```js
const { area } = require("./square.cjs");
```

This does _not_ always translate to named imports in ESM:

```js
import { area } from "./square.cjs";
```

This is because [modules must be linked before evaluated](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Module_graph#from_module_source_to_execution), which means Node must be able to tell if an export called `area` exists before it runs `square.cjs`. Therefore, it can only look for certain code patterns, like `module.exports = { area }` or `module.exports.area = ...`, but it will not 100% succeed, especially if CJS code was hand-written and modifies `module.exports` in a convoluted way. Most common compiler-produced CJS idioms can be correctly analyzed.

In the worst case, you may need to import the whole `module.exports` object, and then destructure it:

```js
import square from "./square.cjs";

const { area } = square;
```

Note that CJS has no concept of a "default export"; when you default-import a CJS module, you are in fact loading the whole `module.exports` object, within which there may be conceptual "named exports" as properties. Compilers would transpile `export default` declarations to CJS code that's essentially `module.exports.default = ...`, and this cannot be directly imported in an ES module (`import { default as area }` is the same as `import area`, which loads the whole `module.exports` object).

```js
// -- square.js --
// This file will be compiled into CJS
export default function area(side) {
  return side ** 2;
}
// Compiled code:
// module.exports.default = function area(side) ...
```

```js
// -- main.mjs --
import square from "./square.js";

// Can't avoid this!
const { default: area } = square;
```

For this reason, if you write ESM syntax that will get compiled to CJS and then imported by native ES modules, you should avoid default exports or provide a named export alias.

```js
// -- square.js --
// Export the exact same value as the default export
export { area };
```

### Packages

When publishing a package, its [`"exports"` field](https://nodejs.org/api/packages.html#package-entry-points) defines the entry points consumers can import. [Conditional exports](https://nodejs.org/api/packages.html#conditional-exports) can select different implementations for different environments or module systems. These package settings are separate from JavaScript `export` declarations, which determine the bindings each module exposes. The [`"main"` field](https://nodejs.org/api/packages.html#main) is now unnecessary and can be replaced by `"exports"`.

For a long time, Node did not allow CJS consumers to import ESM packages without using asynchronous `import()` (allowing `require()` to load ESM came much later). Therefore, packages that wish to publish in native ESM would need to publish a separate CJS copy for consumers still running CJS:

```json
{
  "name": "dual-package",
  "type": "module",
  "exports": {
    ".": {
      "import": "./dist/esm/index.js",
      "require": "./dist/cjs/index.cjs",
      "default": "./dist/esm/index.js"
    }
  }
}
```

This practice, called dual packaging, is unnecessary in current Node.js as long as the package's dependency graph doesn't use top-level `await`. If different parts of your application loaded the same package in CJS and ESM forms, they may not share the same module state, creating subtle bugs.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules/Modules_across_platforms. Licence: CC BY-SA 2.5, code examples CC0.
