# Temporal.Instant: Static methods

- `Temporal.Instant.compare()`
  - : Returns a number (-1, 0, or 1) indicating whether the first instant comes before, is the same as, or comes after the second instant. Equivalent to comparing the `epochNanoseconds` of the two instants.
- `Temporal.Instant.from()`
  - : Creates a new `Temporal.Instant` object from another `Temporal.Instant` object, or an [RFC 9557](#rfc_9557_format) string.
- `Temporal.Instant.fromEpochMilliseconds()`
  - : Creates a new `Temporal.Instant` object from the number of milliseconds since the Unix epoch (midnight at the beginning of January 1, 1970, UTC).
- `Temporal.Instant.fromEpochNanoseconds()`
  - : Creates a new `Temporal.Instant` object from the number of nanoseconds since the Unix epoch (midnight at the beginning of January 1, 1970, UTC).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Instant. Licence: CC BY-SA 2.5, code examples CC0.
