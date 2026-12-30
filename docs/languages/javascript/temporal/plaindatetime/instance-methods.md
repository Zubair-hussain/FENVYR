# Temporal.PlainDateTime: Instance methods

- `Temporal.PlainDateTime.prototype.add()`
  - : Returns a new `Temporal.PlainDateTime` object representing this date-time moved forward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.PlainDateTime.prototype.equals()`
  - : Returns `true` if this date-time is equivalent in value to another date-time (in a form convertible by `Temporal.PlainDateTime.from()`), and `false` otherwise. They are compared both by their date and time values and their calendars, so two date-times from different calendars may be considered equal by `Temporal.PlainDateTime.compare()` but not by `equals()`.
- `Temporal.PlainDateTime.prototype.round()`
  - : Returns a new `Temporal.PlainDateTime` object representing this date-time rounded to the given unit.
- `Temporal.PlainDateTime.prototype.since()`
  - : Returns a new `Temporal.Duration` object representing the duration from another date-time (in a form convertible by `Temporal.PlainDateTime.from()`) to this date-time. The duration is positive if the other date-time is before this date-time, and negative if after.
- `Temporal.PlainDateTime.prototype.subtract()`
  - : Returns a new `Temporal.PlainDateTime` object representing this date-time moved backward by a given duration (in a form convertible by `Temporal.Duration.from()`).
- `Temporal.PlainDateTime.prototype.toJSON()`
  - : Returns a string representing this date-time in the same [RFC 9557 format](#rfc_9557_format) as calling `toString()`. Intended to be implicitly called by `JSON.stringify()`.
- `Temporal.PlainDateTime.prototype.toLocaleString()`
  - : Returns a string with a language-sensitive representation of this date-time.
- `Temporal.PlainDateTime.prototype.toPlainDate()`
  - : Returns a new `Temporal.PlainDate` object representing the date part (year, month, day) of this date-time in the same calendar system.
- `Temporal.PlainDateTime.prototype.toPlainTime()`
  - : Returns a new `Temporal.PlainTime` object representing the time part (hour, minute, second, and subsecond components) of this date-time.
- `Temporal.PlainDateTime.prototype.toString()`
  - : Returns a string representing this date-time in the [RFC 9557 format](#rfc_9557_format).
- `Temporal.PlainDateTime.prototype.toZonedDateTime()`
  - : Returns a new `Temporal.ZonedDateTime` instance representing the same date-time as this plain date-time, but in the specified time zone.
- `Temporal.PlainDateTime.prototype.until()`
  - : Returns a new `Temporal.Duration` object representing the duration from this date-time to another date-time (in a form convertible by `Temporal.PlainDateTime.from()`). The duration is positive if the other date-time is after this date-time, and negative if before.
- `Temporal.PlainDateTime.prototype.valueOf()`
  - : Throws a `TypeError`, which prevents `Temporal.PlainDateTime` instances from being [implicitly converted to primitives](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#primitive_coercion) when used in arithmetic or comparison operations.
- `Temporal.PlainDateTime.prototype.with()`
  - : Returns a new `Temporal.PlainDateTime` object representing this date-time with some fields replaced by new values.
- `Temporal.PlainDateTime.prototype.withCalendar()`
  - : Returns a new `Temporal.PlainDateTime` object representing this date-time interpreted in the new calendar system.
- `Temporal.PlainDateTime.prototype.withPlainTime()`
  - : Returns a new `Temporal.PlainDateTime` object representing this date-time with the time part entirely replaced by the new time (in a form convertible by `Temporal.PlainTime.from()`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/PlainDateTime. Licence: CC BY-SA 2.5, code examples CC0.
