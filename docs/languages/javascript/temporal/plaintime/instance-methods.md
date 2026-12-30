# Temporal.PlainTime: Instance methods

- `Temporal.PlainTime.prototype.add()`
  - : Returns a new `Temporal.PlainTime` object representing this time moved forward by a given duration (in a form convertible by `Temporal.Duration.from()`), wrapping around the clock if necessary.
- `Temporal.PlainTime.prototype.equals()`
  - : Returns `true` if this time is equivalent in value to another time (in a form convertible by `Temporal.PlainTime.from()`), and `false` otherwise. They are compared by their time values. Equivalent to `Temporal.PlainTime.compare(this, other) === 0`.
- `Temporal.PlainTime.prototype.round()`
  - : Returns a new `Temporal.PlainTime` object representing this time rounded to the given unit.
- `Temporal.PlainTime.prototype.since()`
  - : Returns a new `Temporal.Duration` object representing the duration from another time (in a form convertible by `Temporal.PlainTime.from()`) to this time. The duration is positive if the other time is before this time, and negative if after.
- `Temporal.PlainTime.prototype.subtract()`
  - : Returns a new `Temporal.PlainTime` object representing this time moved backward by a given duration (in a form convertible by `Temporal.Duration.from()`), wrapping around the clock if necessary.
- `Temporal.PlainTime.prototype.toJSON()`
  - : Returns a string representing this time in the same [RFC 9557 format](#rfc_9557_format) as calling `toString()`. Intended to be implicitly called by `JSON.stringify()`.
- `Temporal.PlainTime.prototype.toLocaleString()`
  - : Returns a string with a language-sensitive representation of this time.
- `Temporal.PlainTime.prototype.toString()`
  - : Returns a string representing this time in the [RFC 9557 format](#rfc_9557_format).
- `Temporal.PlainTime.prototype.until()`
  - : Returns a new `Temporal.Duration` object representing the duration from this time to another time (in a form convertible by `Temporal.PlainTime.from()`). The duration is positive if the other time is after this time, and negative if before.
- `Temporal.PlainTime.prototype.valueOf()`
  - : Throws a `TypeError`, which prevents `Temporal.PlainTime` instances from being [implicitly converted to primitives](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#primitive_coercion) when used in arithmetic or comparison operations.
- `Temporal.PlainTime.prototype.with()`
  - : Returns a new `Temporal.PlainTime` object representing this time with some fields replaced by new values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/PlainTime. Licence: CC BY-SA 2.5, code examples CC0.
