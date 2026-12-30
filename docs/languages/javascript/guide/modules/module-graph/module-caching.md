# Understanding the module graph: Module caching

_Module caching_ means reusing a module's identity and state. Repeated successful requests from the same importer, with the same specifier and import attributes, must refer to the same module. Different requests can also refer to the same module, such as when two modules import the same dependency. The host determines how requests map to module identities; see [Module caching on the web](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web#module_caching) for browser-specific rules.

This means importers share the module's bindings, including changes made after evaluation. For example, this `counter.js` module keeps a count:

```js
export let count = 0;

export function increment() {
  count++;
}
```

Another module can access the same counter through both static and dynamic imports. The namespace object is shared too.

```js
import * as counter from "./counter.js";

counter.increment();

const sameCounter = await import("./counter.js");
console.log(sameCounter === counter); // true
console.log(sameCounter.count); // 1

sameCounter.increment();
console.log(counter.count); // 2
```

JavaScript provides no standard API for clearing the module cache. If callers need independent state, the module can export a function that creates it:

```js
export function createCounter() {
  let count = 0;
  return {
    increment() {
      return ++count;
    },
  };
}
```

Alternatively, you can add an arbitrary query or fragment to your URL specifier (see [`import()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import#module_namespace_object)).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules/Module_graph. Licence: CC BY-SA 2.5, code examples CC0.
