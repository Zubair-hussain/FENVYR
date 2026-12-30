# Modules: ECMAScript modules: Wasm modules

Importing both WebAssembly module instances and WebAssembly source phase
imports is supported.

Both of these integrations are in line with the
[ES Module Integration Proposal for WebAssembly][].

When WebAssembly is unavailable in the current environment, importing a Wasm
module throws [`ERR_WEBASSEMBLY_NOT_SUPPORTED`](errors.md#err_webassembly_not_supported).
This also applies to source phase imports. Node.js does not provide an
alternative implementation when WebAssembly is unavailable.

### Wasm Source Phase Imports

> Stability: 1.2 - Release candidate

The [Source Phase Imports][] proposal allows the `import source` keyword
combination to import a `WebAssembly.Module` object directly, instead of getting
a module instance already instantiated with its dependencies.

This is useful when needing custom instantiations for Wasm, while still
resolving and loading it through the ES module integration.

For example, to create multiple instances of a module, or to pass custom imports
into a new instance of `library.wasm`:

```js
import source libraryModule from './library.wasm';

const instance1 = await WebAssembly.instantiate(libraryModule, importObject1);

const instance2 = await WebAssembly.instantiate(libraryModule, importObject2);
```

In addition to the static source phase, there is also a dynamic variant of the
source phase via the `import.source` dynamic phase import syntax:

```js
const dynamicLibrary = await import.source('./library.wasm');

const instance = await WebAssembly.instantiate(dynamicLibrary, importObject);
```

### JavaScript String Builtins

> Stability: 1.2 - Release candidate

When importing WebAssembly modules, the
[WebAssembly JS String Builtins Proposal][] is automatically enabled through the
ESM Integration. This allows WebAssembly modules to directly use efficient
compile-time string builtins from the `wasm:js-string` namespace.

For example, the following Wasm module exports a string `getLength` function using
the `wasm:js-string` `length` builtin:

```text
(module
  ;; Compile-time import of the string length builtin.
  (import "wasm:js-string" "length" (func $string_length (param externref) (result i32)))

  ;; Define getLength, taking a JS value parameter assumed to be a string,
  ;; calling string length on it and returning the result.
  (func $getLength (param $str externref) (result i32)
    local.get $str
    call $string_length
  )

  ;; Export the getLength function.
  (export "getLength" (func $get_length))
)
```

```js
import { getLength } from './string-len.wasm';
getLength('foo'); // Returns 3.
```

Wasm builtins are compile-time imports that are linked during module compilation
rather than during instantiation. They do not behave like normal module graph
imports and they cannot be inspected via `WebAssembly.Module.imports(mod)`
or virtualized unless recompiling the module using the direct
`WebAssembly.compile` API with string builtins disabled.

String constants may also be imported from the `wasm:js/string-constants` builtin
import URL, allowing static JS string globals to be defined:

```text
(module
  (import "wasm:js/string-constants" "hello" (global $hello externref))
)
```

Importing a module in the source phase before it has been instantiated will also
use the compile-time builtins automatically:

```js
import source mod from './string-len.wasm';
const { exports: { getLength } } = await WebAssembly.instantiate(mod, {});
getLength('foo'); // Also returns 3.
```

### Wasm Instance Phase Imports

> Stability: 1.1 - Active development

Instance imports allow any `.wasm` files to be imported as normal modules,
supporting their module imports in turn.

For example, an `index.js` containing:

```js
import * as M from './library.wasm';
console.log(M);
```

executed under:

```bash
node index.mjs
```

would provide the exports interface for the instantiation of `library.wasm`.

### Reserved Wasm Namespaces

When importing WebAssembly module instances, they cannot use import module
names or import/export names that start with reserved prefixes:

* `wasm-js:` - reserved in all module import names, module names and export
  names.
* `wasm:` - reserved in module import names and export names (imported module
  names are allowed in order to support future builtin polyfills).

Importing a module using the above reserved names will throw a
`WebAssembly.LinkError`.

<i id="esm_experimental_top_level_await"></i>

---
Source: Node.js documentation, https://nodejs.org/api/esm.html. Licence: MIT.
