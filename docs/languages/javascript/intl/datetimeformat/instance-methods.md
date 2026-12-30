# Intl.DateTimeFormat: Instance methods

- `Intl.DateTimeFormat.prototype.format()`
  - : Getter function that formats a date according to the locale and formatting options of this `DateTimeFormat` object.
- `Intl.DateTimeFormat.prototype.formatRange()`
  - : This method receives two [Dates](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Date) and formats the date range in the most concise way based on the locale and options provided when instantiating `DateTimeFormat`.
- `Intl.DateTimeFormat.prototype.formatRangeToParts()`
  - : This method receives two [Dates](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Date) and returns an Array of objects containing the locale-specific tokens representing each part of the formatted date range.
- `Intl.DateTimeFormat.prototype.formatToParts()`
  - : Returns an `Array` of objects representing the date string in parts that can be used for custom locale-aware formatting.
- `Intl.DateTimeFormat.prototype.resolvedOptions()`
  - : Returns a new object with properties reflecting the locale and formatting options computed during initialization of the object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/DateTimeFormat. Licence: CC BY-SA 2.5, code examples CC0.
