# Temporal.Instant: Instance methods

- `Temporal.Instant.prototype.add()`
  - : Returns a new `Temporal.Instant` object representing this instant moved forward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.Instant.prototype.equals()`
  - : Returns `true` if this instant is equivalent in value to another instant (in a form convertible by `Temporal.Instant.from()`), and `false` otherwise. They are compared by their epoch nanoseconds. Equivalent to `Temporal.Instant.compare(this, other) === 0`.
- `Temporal.Instant.prototype.round()`
  - : Returns a new `Temporal.Instant` object representing this instant rounded to the given unit.
- `Temporal.Instant.prototype.since()`
  - : Returns a new `Temporal.Duration` object representing the duration from another instant (in a form convertible by `Temporal.Instant.from()`) to this instant. The duration is positive if the other instant is before this instant, and negative if after.
- `Temporal.Instant.prototype.subtract()`
  - : Returns a new `Temporal.Instant` object representing this instant moved backward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.Instant.prototype.toJSON()`
  - : Returns a string representing this instant in the same [RFC 9557 format](#rfc_9557_format) as calling `toString()`. Intended to be implicitly called by `JSON.stringify()`.
- `Temporal.Instant.prototype.toLocaleString()`
  - : Returns a string with a language-sensitive representation of this instant. In implementations with [`Intl.DateTimeFormat` API](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/DateTimeFormat) support, this method delegates to `Intl.DateTimeFormat`.
- `Temporal.Instant.prototype.toString()`
  - : Returns a string representing this instant in the [RFC 9557 format](#rfc_9557_format) using the specified time zone.
- `Temporal.Instant.prototype.toZonedDateTimeISO()`
  - : Returns a new `Temporal.ZonedDateTime` object representing this instant in the specified time zone using the ISO 8601 calendar system.
- `Temporal.Instant.prototype.until()`
  - : Returns a new `Temporal.Duration` object representing the duration from this instant to another instant (in a form convertible by `Temporal.Instant.from()`). The duration is positive if the other instant is after this instant, and negative if before.
- `Temporal.Instant.prototype.valueOf()`
  - : Throws a `TypeError`, which prevents `Temporal.Instant` instances from being [implicitly converted to primitives](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#primitive_coercion) when used in arithmetic or comparison operations.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Instant. Licence: CC BY-SA 2.5, code examples CC0.
