# Error: Description

Runtime errors result in new `Error` objects being created and thrown.

`Error` is a serializable object, so it can be cloned with `structuredClone()` or copied between [Workers](https://developer.mozilla.org/en-US/docs/Web/API/Worker) using `postMessage()`.

### Error types

Besides the generic `Error` constructor, there are other core error constructors in JavaScript. For client-side exceptions, see [Exception handling statements](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Control_flow_and_error_handling#exception_handling_statements).

- `EvalError`
  - : Creates an instance representing an error that occurs regarding the global function `eval()`.
- `RangeError`
  - : Creates an instance representing an error that occurs when a numeric variable or parameter is outside its valid range.
- `ReferenceError`
  - : Creates an instance representing an error that occurs when de-referencing an invalid reference.
- `SyntaxError`
  - : Creates an instance representing a syntax error.
- `TypeError`
  - : Creates an instance representing an error that occurs when a variable or parameter is not of a valid type.
- `URIError`
  - : Creates an instance representing an error that occurs when `encodeURI()` or `decodeURI()` are passed invalid parameters.
- `AggregateError`
  - : Creates an instance representing several errors wrapped in a single error when multiple errors need to be reported by an operation, for example by `Promise.any()`.
- `InternalError` (not standard)
  - : Creates an instance representing an error that occurs when an internal error in the JavaScript engine is thrown. E.g. "too much recursion".

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Error. Licence: CC BY-SA 2.5, code examples CC0.
