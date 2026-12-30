# Logger: logger.getDefaultProvider()

* Returns: {Object}

Returns the provider used when a logger is created without an explicit provider.
Until set, the first call or logger creation lazily creates a
[`ConsoleProvider`][]. The same default provider is reused by subsequent loggers.

The default provider is process-wide. `node:logger` and every copy of the
[`@nodejs/logger`][] package loaded in the process share the same default
provider, so that libraries can create loggers without an explicit provider
and still log to the provider configured by the application, whichever of them
it used. `instanceof` checks against provider classes from another copy fail.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
