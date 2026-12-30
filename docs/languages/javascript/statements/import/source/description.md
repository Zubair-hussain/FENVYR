# import source: Description

By default, the `import` declaration performs many tasks at once: resolving the module specifier, fetching the module source code, parsing (potentially discovering transitive dependencies), linking, and evaluating it. This form of eager evaluation is not always desirable, especially when the module source code is intended to be evaluated in some other context, such as a worker thread.

The _import phase modifier_ allows the module import process to stop at a particular phase. By adding `source` after `import`, the source code is parsed and compiled but remains unlinked and unevaluated. The source import does not load the module's transitive dependencies.

Traditionally, the only way to run a part of the pipeline was to manually implement the entirety of it. For example, with WebAssembly, you first use [`fetch()`](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API) to retrieve the module's binary bytes, and later compile them using [`WebAssembly.compile()`](https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/compile_static), or compile the response stream using [`WebAssembly.compileStreaming()`](https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/compileStreaming_static), into a `WebAssembly.Module` object.

```js
const myModuleSource = await WebAssembly.compileStreaming(
  fetch("./my-module.wasm"),
);
```

This kind of manual workflow is problematic for several reasons:

- It involves too much low-level manipulation, which may be inconsistent with the default module loader's behavior, such as caching, HTTP header settings, and module specifier resolution.
- It is imperative, making it difficult to reason about the module's dependencies and their evaluation order, especially for bundlers or other analysis tools.
- Userland evaluation of the raw source code is incompatible with strict [CSP](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) settings.

Using source phase imports avoids these problems.

```js
import source myModuleSource from "./my-module.wasm";
```

The object obtained from this import is an instance of a subclass of `AbstractModuleSource`. Each module type that supports source phase imports defines its own subclass. For WebAssembly, the subclass is [`WebAssembly.Module`](https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/Module). This object is cached for the specific module so that later source imports resolving to the same module return the exact same object.

Unlike [`import defer`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/defer), using source import also defers linking. Loading dependencies and linking up front catches missing dependencies or invalid imports before the module is used. Source-phase imports instead leave dependencies unloaded and allow you to control how the module is instantiated. For example, you can instantiate a source-imported WebAssembly module multiple times with different imports, or send it to a worker for instantiation there.

Unlike [`import()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import), the source-imported module is fetched and compiled up front without evaluating it. `import source` also enjoys most benefits of a static declaration, such as better static analysis.

Note that only the "default import" syntax is supported. You cannot use `import source { property } from "./my-module.wasm"`, etc.

### Importing WebAssembly source

For WebAssembly, you supply the imported values when instantiating the module:

```js
import source myModuleSource from "./my-module.wasm";

const instance = await WebAssembly.instantiate(myModuleSource, {
  env: { log: console.log },
});
const { exports } = instance;
```

Unlike an ordinary WebAssembly module import, this creates a new instance with the imports you provide, rather than using the cached instance linked by the module loader. Its `exports` object is not a JavaScript module namespace object. For example, WebAssembly globals are exposed as `WebAssembly.Global` objects through `instance.exports`, whereas the ESM integration exposes their values to JavaScript importers.

> [!NOTE]
> Support for source phase imports of WebAssembly does not imply support for ordinary WebAssembly module imports. A host may support `import source mod from "./mod.wasm"` while rejecting `import * as ns from "./mod.wasm"`.

Source imports use the host's module loader, including its compilation settings. They are not necessarily equivalent to calling `WebAssembly.compileStreaming()` with default options. For example, [Node.js enables JavaScript string builtins for Wasm imports](https://nodejs.org/api/esm.html#javascript-string-builtins) and rejects reserved import and export names. Use the direct WebAssembly compilation APIs when you need custom compilation options.

### Importing JavaScript source

For JavaScript (assuming the proposed `import(moduleSource)` support, also in [ECMAScript Module Phase Imports](https://github.com/tc39/proposal-esm-phase-imports)):

```js
import * as namespace from "./my-module.js";

// Is equivalent to:

import source myModuleSource from "./my-module.js";

const namespace = await import(myModuleSource);
```

### Caching semantics

The modifier applies to an import, not to the module itself. If another part of the application imports the same module without `source`, the module is evaluated as usual. Both forms share the same module state, and the module's code executes at most once. Changing the import phase does not create a separate module in the cache:

```js
import * as x from "foo";
import source xSource from "foo";

console.log((await import(xSource)) === x); // true
```

> [!NOTE]
> This cached instance is reused when you use `import()`, but not when you manually instantiate WebAssembly. Each call to `WebAssembly.instantiate(modSource, imports)` or `new WebAssembly.Instance(modSource, imports)` creates a new instance and runs its initialization, including any start function. In contrast, `WebAssembly.compileStreaming()` only compiles; it does not execute the module or use the ESM module cache.

In contrast, [import attributes](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/with) can affect module identity. For example, in a host that supports text modules, these two declarations request different module types:

```js
import * as mod from "./module.js";
import text from "./module.js" with { type: "text" };
```

The two imports are considered to be from different modules that happen to share the same string specifier (on the web, they will be requested with different HTTP headers). The supported attributes and their effects on loading and module identity are defined by the host.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/import/source. Licence: CC BY-SA 2.5, code examples CC0.
