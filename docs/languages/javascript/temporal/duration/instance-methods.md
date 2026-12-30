# Temporal.Duration: Instance methods

- `Temporal.Duration.prototype.abs()`
  - : Returns a new `Temporal.Duration` object with the absolute value of this duration (all fields keep the same magnitude, but sign becomes positive).
- `Temporal.Duration.prototype.add()`
  - : Returns a new `Temporal.Duration` object with the sum of this duration and a given duration (in a form convertible by `Temporal.Duration.from()`). The result is [balanced](#duration_balancing).
- `Temporal.Duration.prototype.negated()`
  - : Returns a new `Temporal.Duration` object with the negated value of this duration (all fields keep the same magnitude, but sign becomes reversed).
- `Temporal.Duration.prototype.round()`
  - : Returns a new `Temporal.Duration` object with the duration rounded to the given smallest unit and/or [balanced](#duration_balancing) to the given largest unit.
- `Temporal.Duration.prototype.subtract()`
  - : Returns a new `Temporal.Duration` object with the difference between this duration and a given duration (in a form convertible by `Temporal.Duration.from()`). Equivalent to [adding](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Duration/add) the [negated](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Duration/negated) value of the other duration.
- `Temporal.Duration.prototype.toJSON()`
  - : Returns a string representing this duration in the same [ISO 8601 format](#iso_8601_duration_format) as calling `toString()`. Intended to be implicitly called by `JSON.stringify()`.
- `Temporal.Duration.prototype.toLocaleString()`
  - : Returns a string with a language-sensitive representation of this duration. In implementations with [`Intl.DurationFormat` API](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/DurationFormat) support, this method delegates to `Intl.DurationFormat`.
- `Temporal.Duration.prototype.toString()`
  - : Returns a string representing this duration in the [ISO 8601 format](#iso_8601_duration_format).
- `Temporal.Duration.prototype.total()`
  - : Returns a number representing the total duration in the given unit.
- `Temporal.Duration.prototype.valueOf()`
  - : Throws a `TypeError`, which prevents `Temporal.Duration` instances from being [implicitly converted to primitives](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#primitive_coercion) when used in arithmetic or comparison operations.
- `Temporal.Duration.prototype.with()`
  - : Returns a new `Temporal.Duration` object representing this duration with some fields replaced by new values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Duration. Licence: CC BY-SA 2.5, code examples CC0.
