# Temporal.PlainMonthDay: Instance methods

- `Temporal.PlainMonthDay.prototype.equals()`
  - : Returns `true` if this month-day is equivalent in value to another month-day (in a form convertible by `Temporal.PlainMonthDay.from()`), and `false` otherwise. They are compared both by their date values and their calendars.
- `Temporal.PlainMonthDay.prototype.toJSON()`
  - : Returns a string representing this month-day in the same [RFC 9557 format](#rfc_9557_format) as calling `toString()`. Intended to be implicitly called by `JSON.stringify()`.
- `Temporal.PlainMonthDay.prototype.toLocaleString()`
  - : Returns a string with a language-sensitive representation of this month-day.
- `Temporal.PlainMonthDay.prototype.toPlainDate()`
  - : Returns a new `Temporal.PlainDate` object representing this month-day and a supplied year in the same calendar system.
- `Temporal.PlainMonthDay.prototype.toString()`
  - : Returns a string representing this month-day in the [RFC 9557 format](#rfc_9557_format).
- `Temporal.PlainMonthDay.prototype.valueOf()`
  - : Throws a `TypeError`, which prevents `Temporal.PlainMonthDay` instances from being [implicitly converted to primitives](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#primitive_coercion) when used in arithmetic or comparison operations.
- `Temporal.PlainMonthDay.prototype.with()`
  - : Returns a new `Temporal.PlainMonthDay` object representing this month-day with some fields replaced by new values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/PlainMonthDay. Licence: CC BY-SA 2.5, code examples CC0.
