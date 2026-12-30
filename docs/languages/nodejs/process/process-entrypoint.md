# Process: process.entrypoint

* Type: {string | undefined}

The URL of the entry point that Node.js was started with, such as
`'file:///path/to/app.js'`. Worker threads inherit this value. If Node.js was
started without an entry point, such as in the REPL, the value is {undefined}.

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
