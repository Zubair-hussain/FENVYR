# import source: Examples

### Instantiating a module with different imports

Suppose `counter.wasm` imports an immutable `i32` global named `initial` from `env`, initializes an internal counter from it, and exports a function named `increment`. You can reuse its compiled source with different imports and independent internal counters:

```js
import source counterSource from "./counter.wasm";

const first = await WebAssembly.instantiate(counterSource, {
  env: { initial: 0 },
});
const second = await WebAssembly.instantiate(counterSource, {
  env: { initial: 100 },
});

console.log(first.exports.increment()); // 1
console.log(first.exports.increment()); // 2
console.log(second.exports.increment()); // 101
```

Each instance has its own internal state, although explicitly imported memories, tables, or other mutable objects can be shared between instances. You can also [send the compiled source to a worker](https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/Module#obtaining_the_module_using_import_source) for instantiation there.

### Exporting a module source

There is no `export source` syntax (see [`export`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/export#re-exporting_aggregating) for more information). You can import a module source and then export its binding without instantiating or evaluating the module:

```js
// -- sources.js --
import source counterSource from "./counter.wasm";

export { counterSource };
```

```js
// -- main.js --
import { counterSource } from "./sources.js";

const instance = new WebAssembly.Instance(counterSource, {
  env: { initial: 0 },
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/import/source. Licence: CC BY-SA 2.5, code examples CC0.
