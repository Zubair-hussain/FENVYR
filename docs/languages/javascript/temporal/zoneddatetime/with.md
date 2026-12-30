# Temporal.ZonedDateTime.prototype.with()

The **`with()`** method of `Temporal.ZonedDateTime` instances returns a new `Temporal.ZonedDateTime` object representing this date-time with some fields replaced by new values. Because all `Temporal` objects are designed to be immutable, this method essentially functions as the setter for the date-time's fields.

To replace the `calendarId` property, use the `withCalendar()` method. To replace the `timeZoneId` property, use the `withTimeZone()` method.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/ZonedDateTime/with. Licence: CC BY-SA 2.5, code examples CC0.
