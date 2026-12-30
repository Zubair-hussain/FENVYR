# Process: process.setUncaughtExceptionCaptureCallback(fn)

* `fn` {Function|null}

The `process.setUncaughtExceptionCaptureCallback()` function sets a function
that will be invoked when an uncaught exception occurs, which will receive the
exception value itself as its first argument.

If such a function is set, the [`'uncaughtException'`][] event will
not be emitted. If `--abort-on-uncaught-exception` was passed from the
command line or set through [`v8.setFlagsFromString()`][], the process will
not abort. Actions configured to take place on exceptions such as report
generations will be affected too

To unset the capture function,
`process.setUncaughtExceptionCaptureCallback(null)` may be used. Calling this
method with a non-`null` argument while another capture function is set will
throw an error.

To register multiple callbacks that can coexist, use
[`process.addUncaughtExceptionCaptureCallback()`][] instead.

---
Source: Node.js documentation, https://nodejs.org/api/process.html. Licence: MIT.
