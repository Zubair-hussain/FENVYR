# Temporal.PlainDate: Instance methods

- `Temporal.PlainDate.prototype.add()`
  - : Returns a new `Temporal.PlainDate` object representing this date moved forward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.PlainDate.prototype.equals()`
  - : Returns `true` if this date is equivalent in value to another date (in a form convertible by `Temporal.PlainDate.from()`), and `false` otherwise. They are compared both by their date values and their calendars.
- `Temporal.PlainDate.prototype.since()`
  - : Returns a new `Temporal.Duration` object representing the duration from another date (in a form convertible by `Temporal.PlainDate.from()`) to this date. The duration is positive if the other date is before this date, and negative if after.
- `Temporal.PlainDate.prototype.subtract()`
  - : Returns a new `Temporal.PlainDate` object representing this date moved backward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.PlainDate.prototype.toJSON()`
  - : Returns a string representing this date in the same [RFC 9557 format](#rfc_9557_format) as calling `toString()`. Intended to be implicitly called by `JSON.stringify()`.
- `Temporal.PlainDate.prototype.toLocaleString()`
  - : Returns a string with a language-sensitive representation of this date.
- `Temporal.PlainDate.prototype.toPlainDateTime()`
  - : Returns a new `Temporal.PlainDateTime` object representing this date and a supplied time in the same calendar system.
- `Temporal.PlainDate.prototype.toPlainMonthDay()`
  - : Returns a new `Temporal.PlainMonthDay` object representing the `monthCode` and `day` of this date in the same calendar system.
- `Temporal.PlainDate.prototype.toPlainYearMonth()`
  - : Returns a new `Temporal.PlainYearMonth` object representing the `year` and `month` of this date in the same calendar system.
- `Temporal.PlainDate.prototype.toString()`
  - : Returns a string representing this date in the [RFC 9557 format](#rfc_9557_format).
- `Temporal.PlainDate.prototype.toZonedDateTime()`
  - : Returns a new `Temporal.ZonedDateTime` object representing this date, a supplied time, and a supplied time zone, in the same calendar system.
- `Temporal.PlainDate.prototype.until()`
  - : Returns a new `Temporal.Duration` object representing the duration from this date to another date (in a form convertible by `Temporal.PlainDate.from()`). The duration is positive if the other date is after this date, and negative if before.
- `Temporal.PlainDate.prototype.valueOf()`
  - : Throws a `TypeError`, which prevents `Temporal.PlainDate` instances from being [implicitly converted to primitives](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#primitive_coercion) when used in arithmetic or comparison operations.
- `Temporal.PlainDate.prototype.with()`
  - : Returns a new `Temporal.PlainDate` object representing this date with some fields replaced by new values.
- `Temporal.PlainDate.prototype.withCalendar()`
  - : Returns a new `Temporal.PlainDate` object representing this date interpreted in the new calendar system.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/PlainDate. Licence: CC BY-SA 2.5, code examples CC0.
