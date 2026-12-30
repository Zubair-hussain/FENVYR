# Logger: Log events

Providers receive a log event with the following properties:

* `timestamp` {number} Milliseconds since the Unix epoch.
* `level` {Object}
  * `name` {string} The level name.
  * `value` {number} The numeric level value. Larger values are more severe.
* `name` {string|undefined} The logger name.
* `message` {any} The log message value.
* `bindings` {Object} Attributes associated with the logger and its parents.
* `attributes` {Object} Attributes supplied for this event.

A new event object is created for each log call and is not frozen. The
`attributes` object is a shallow copy of the attributes supplied for the event
and is not frozen. Built-in levels and the logger's bindings are shared between
events and are shallowly frozen. When a direct value of the bindings is a
function, `bindings` is instead a new, unfrozen copy. The message value is
retained as provided and is not cloned or frozen. Nested values are not cloned
or frozen. Providers should treat the entire event as read-only, since an
[`AggregateProvider`][] passes the same event to each of its providers, and
must copy nested values before retaining or modifying them asynchronously.

If a direct value of `bindings` or `attributes` is a function, the logger invokes
it for every event and replaces it in the event with the returned value. Nested
functions are not invoked.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
