# Temporal.PlainYearMonth: Instance methods

- `Temporal.PlainYearMonth.prototype.add()`
  - : Returns a new `Temporal.PlainYearMonth` object representing this year-month moved forward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.PlainYearMonth.prototype.equals()`
  - : Returns `true` if this year-month is equivalent in value to another year-month (in a form convertible by `Temporal.PlainYearMonth.from()`), and `false` otherwise. They are compared both by their underlying ISO date values and their calendars, so two year-months from different calendars may be considered equal by `Temporal.PlainYearMonth.compare()` but not by `equals()`.
- `Temporal.PlainYearMonth.prototype.since()`
  - : Returns a new `Temporal.Duration` object representing the duration from another year-month (in a form convertible by `Temporal.PlainYearMonth.from()`) to this year-month. The duration is positive if the other month is before this month, and negative if after.
- `Temporal.PlainYearMonth.prototype.subtract()`
  - : Returns a new `Temporal.PlainYearMonth` object representing this year-month moved backward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.PlainYearMonth.prototype.toJSON()`
  - : Returns a string representing this year-month in the same [RFC 9557 format](#rfc_9557_format) as calling `toString()`. Intended to be implicitly called by `JSON.stringify()`.
- `Temporal.PlainYearMonth.prototype.toLocaleString()`
  - : Returns a string with a language-sensitive representation of this year-month.
- `Temporal.PlainYearMonth.prototype.toPlainDate()`
  - : Returns a new `Temporal.PlainDate` object representing this year-month and a supplied day in the same calendar system.
- `Temporal.PlainYearMonth.prototype.toString()`
  - : Returns a string representing this year-month in the [RFC 9557 format](#rfc_9557_format).
- `Temporal.PlainYearMonth.prototype.until()`
  - : Returns a new `Temporal.Duration` object representing the duration from this year-month to another year-month (in a form convertible by `Temporal.PlainYearMonth.from()`). The duration is positive if the other month is after this month, and negative if before.
- `Temporal.PlainYearMonth.prototype.valueOf()`
  - : Throws a `TypeError`, which prevents `Temporal.PlainYearMonth` instances from being [implicitly converted to primitives](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#primitive_coercion) when used in arithmetic or comparison operations.
- `Temporal.PlainYearMonth.prototype.with()`
  - : Returns a new `Temporal.PlainYearMonth` object representing this year-month with some fields replaced by new values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/PlainYearMonth. Licence: CC BY-SA 2.5, code examples CC0.
