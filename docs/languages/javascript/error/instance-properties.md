# Error: Instance properties

These properties are defined on `Error.prototype` and shared by all `Error` instances.

- `Error.prototype.constructor`
  - : The constructor function that created the instance object. For `Error` instances, the initial value is the `Error` constructor.
- `Error.prototype.name`
  - : Represents the name for the type of error. For `Error.prototype.name`, the initial value is `"Error"`. Subclasses like `TypeError` and `SyntaxError` provide their own `name` properties.
- `Error.prototype.stack` (not standard)
  - : A non-standard property for a stack trace.

These properties are own properties of each `Error` instance.

- `cause`
  - : Error cause indicating the reason why the current error is thrown — usually another caught error. For user-created `Error` objects, this is the value provided as the `cause` property of the constructor's second argument.
- `columnNumber` (not standard)
  - : A non-standard Mozilla property for the column number in the line that raised this error.
- `fileName` (not standard)
  - : A non-standard Mozilla property for the path to the file that raised this error.
- `lineNumber` (not standard)
  - : A non-standard Mozilla property for the line number in the file that raised this error.
- `message`
  - : Error message. For user-created `Error` objects, this is the string provided as the constructor's first argument.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Error. Licence: CC BY-SA 2.5, code examples CC0.
