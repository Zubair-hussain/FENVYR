# import(): Syntax

```js
import(moduleName)
import(moduleName, options)
```

The `import()` call is a syntax that closely resembles a function call, but `import` itself is a keyword, not a function. You cannot alias it like `const myImport = import`, which will throw a `SyntaxError`.

[Trailing commas](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Trailing_commas) are only allowed if the runtime also supports `options`. Check [browser compatibility](#browser_compatibility).

### Parameters

- `moduleName`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above. Its value is coerced to a [string](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String#string_coercion) specifying the module to import. The resolution of the specifier is host-specified, but always follows the same algorithm as static [import declarations](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import).
- `options` (optional)
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above. It evaluates to `undefined` or an object containing import options. The following key is recognized:
    - `with`
      - : The [import attributes](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/with).

### Return value

Returns a promise which:

- If the referenced module is loaded and [evaluated](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Module_graph#evaluating_modules) successfully, fulfills to a [module namespace object](#module_namespace_object): an object containing all exports from `moduleName`.
- If the [coercion to string](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String#string_coercion) of `moduleName` throws, rejects with the thrown error.
- If module [fetching](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Module_graph#loading_the_graph) fails, rejects with a host-defined error (Node typically uses `Error`, while browsers use `TypeError`). Common causes may include:
  - In a file-system-based module system (Node.js, for example), if accessing the file system fails (permission denied, file not found, etc.).
  - In a web-based module system (browsers, for example), if the network request fails (not connected to the Internet, CORS issue, etc.) or an HTTP error occurs (404, 500, etc.).
- If parsing or [linking](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Module_graph#linking_modules) fails, rejects with the corresponding error, typically a `SyntaxError`.
- If evaluation of the referenced module or one of its dependencies throws, rejects with the thrown error.

> [!NOTE]
> `import()` never synchronously throws an error.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/import. Licence: CC BY-SA 2.5, code examples CC0.
