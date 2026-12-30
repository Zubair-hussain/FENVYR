# Errors

Applications running in Node.js will generally experience the following
categories of errors:

* Standard JavaScript errors such as {EvalError}, {SyntaxError}, {RangeError},
  {ReferenceError}, {TypeError}, and {URIError}.
* Standard `DOMException`s.
* System errors triggered by underlying operating system constraints such
  as attempting to open a file that does not exist or attempting to send data
  over a closed socket.
* `AssertionError`s are a special class of error that can be triggered when
  Node.js detects an exceptional logic violation that should never occur. These
  are raised typically by the `node:assert` module.
* User-specified errors triggered by application code.

All JavaScript and system errors raised by Node.js inherit from, or are
instances of, the standard JavaScript {Error} class and are guaranteed
to provide _at least_ the properties available on that class.

The [`error.message`][] property of errors raised by Node.js may be changed in
any versions. Use [`error.code`][] to identify an error instead. For a
`DOMException`, use [`domException.name`][] to identify its type.

---
Source: Node.js documentation, https://nodejs.org/api/errors.html. Licence: MIT.
