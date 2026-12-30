# import(): Description

The import declaration syntax (`import something from "somewhere"`) is static and makes the imported module an eager dependency of the importing module. Dynamic imports allow one to circumvent the syntactic rigidity of import declarations and load a module conditionally or on demand. The following are some reasons why you might need to use dynamic import:

- When importing statically significantly slows the loading of your code or increases your program's memory usage, and there is a low likelihood that you will need the code you are importing, or you will not need it until a later time.
- When the module you are importing does not exist at load time.
- When the import specifier string needs to be constructed dynamically. (Static import only supports static specifiers.)
- When the module being imported has side effects, and you do not want those side effects unless some condition is true. (It is recommended not to have any side effects in a module, but you sometimes cannot control this in your module dependencies.)
- When you are in a non-module environment (for example, `eval` or a script file).

Use dynamic import only when necessary. The static form is preferable for loading initial dependencies, and can benefit more readily from static analysis tools and [tree shaking](https://developer.mozilla.org/en-US/docs/Glossary/Tree_shaking). If your only goal is to defer the execution of the loaded code until when it's used, consider using [`import defer`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/defer).

If your file is not run as a module (if it's referenced in an HTML file, the script tag must have `type="module"`), you will not be able to use static import declarations. On the other hand, the asynchronous dynamic import syntax is available in both scripts and modules, allowing you to import modules into non-module environments, subject to the execution-context restrictions below.

The `options` parameter allows different kinds of import options. For example, [import attributes](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/with):

```js
import("./data.json", { with: { type: "json" } });
```

Dynamic module import is not permitted in all execution contexts.
For example, `import()` can be used in the main thread, a shared worker, or a dedicated worker, but its promise rejects if called within a [service worker](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API) or a [worklet](https://developer.mozilla.org/en-US/docs/Web/API/Worklet).

"Phase modifiers" for `import` statements can also be used with dynamic imports:

- [`import.defer()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import/defer)
- [`import.source()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import/source)

Each of these syntaxes is considered a distinct type of expression.

### Module namespace object

A _module namespace object_ is an object that describes all unambiguous exports from a module. Its exported names are fixed, but their values reflect live bindings. It is created when needed, which can be during linking, before the module is evaluated. There are two ways to access the module namespace object of a module: through a [namespace import](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import#namespace_import) (`import * as name from moduleName`), or through the fulfillment value of a dynamic import.

The module namespace object is a [sealed](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object/isSealed) object with [`null` prototype](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object#null-prototype_objects). This means all string keys of the object correspond to the exports of the module and there are never extra keys. All keys are [enumerable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Enumerability_and_ownership_of_properties) in lexicographic order (i.e., the default behavior of [`Array.prototype.sort()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/sort#description)), with the default export available as a key called `default`. In addition, the module namespace object has a [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property with the value `"Module"`, used in `Object.prototype.toString()`.

The string properties are non-configurable and writable when you use `Object.getOwnPropertyDescriptors()` to get their descriptors. However, they are effectively read-only, because you cannot re-assign a property to a new value. This behavior mirrors the fact that static imports create "[live bindings](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import#imported_values_can_only_be_modified_by_the_exporter)" — the values can be re-assigned by the module exporting them, but not by the module importing them. The writability of the properties reflects the possibility of the values changing, because non-configurable and non-writable properties must be constant. For example, you can re-assign the exported value of a variable, and the new value can be observed in the module namespace object.

Each (normalized) module specifier corresponds to a unique module namespace object, so the following is generally true:

```js
import * as mod from "/my-module.js";

import("/my-module.js").then((mod2) => {
  console.log(mod === mod2); // true
});
```

Except in one curious case: because a promise never fulfills to a [thenable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise#thenables), if the `my-module.js` module exports a function called `then()`, that function will automatically get called when the dynamic import's promise is fulfilled, as part of the [promise resolution](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise/Promise#the_resolve_function) process.

```js
// -- my-module.js --
export function then(resolve) {
  console.log("then() called");
  resolve(1);
}
```

```js
// -- main.js --
import * as mod from "/my-module.js";

import("/my-module.js").then((mod2) => {
  // Logs "then() called"
  console.log(mod === mod2); // false
});
```

> [!WARNING]
> Do not export a function called `then()` from a module. This will cause the module to behave differently when imported dynamically than when imported statically.

This aggressive caching ensures that a piece of JavaScript code is never executed more than once, even if it is imported multiple times. Future imports (assuming previous success in the same environment) don't even result in HTTP requests or disk access. If you do need to re-import and re-evaluate a module without restarting the entire JavaScript environment, one possible trick is to use a unique query parameter in the module specifier. This works in non-browser runtimes that support URL specifiers too.

```js
import(`/my-module.js?t=${Date.now()}`);
```

Note that this can lead to memory leaks in a long-running application, because the engine cannot safely garbage-collect any module namespace objects. Currently, there is no way to manually clear the cache of module namespace objects.

You can also use the [Fetch API](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API) to fetch module source code as text, and then evaluate the module manually depending on the module type:

- For JavaScript modules, you can dynamically import the source code as a [`blob:` URL](https://developer.mozilla.org/en-US/docs/Web/API/URL/createObjectURL_static) in browsers, or use [`vm.Module`](https://nodejs.org/docs/latest/api/vm.html#class-vmmodule) to evaluate it in Node.js.
- For JSON modules, you can parse the source code using `JSON.parse()`.
- For CSS modules, you can create a new `CSSStyleSheet` object and use its [`replace()`](https://developer.mozilla.org/en-US/docs/Web/API/CSSStyleSheet/replace) method to populate it with the source code.

However, this is semantically not the same as dynamic import, because user-agent settings like [fetch destination](https://developer.mozilla.org/en-US/docs/Web/API/Request/destination), [CSP](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP), or [module resolution](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import.meta/resolve) may not be applied correctly.

A module is imported in three steps: loading (fetching and parsing the module and its dependencies), linking (resolving imports and preparing bindings), and evaluating (executing the parsed code). Evaluation failures are cached, so subsequent imports of the same module propagate the error without executing it again. Linking can be retried, but the same graph of JavaScript module records will encounter the same linking error.

Caching of loading failures depends on the host and the kind of failure. In browsers, the module map is separate from the HTTP cache. The [HTML specification](https://html.spec.whatwg.org/multipage/webappapis.html#fetch-a-single-module-script) requires failed fetches, including HTTP error responses, to be removed from the module map so a later import can retry. The HTTP cache may still supply a cached error response. Parse errors, however, are retained in the module map, so retrying the same module does not fetch corrected source.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/import. Licence: CC BY-SA 2.5, code examples CC0.
