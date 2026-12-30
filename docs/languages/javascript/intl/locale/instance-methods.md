# Intl.Locale: Instance methods

- `Intl.Locale.prototype.getCalendars()`
  - : Returns an `Array` of available calendar identifiers, according to the locale's rules.
- `Intl.Locale.prototype.getCollations()`
  - : Returns an `Array` of the collation types for the `Locale`.
- `Intl.Locale.prototype.getHourCycles()`
  - : Returns an `Array` of hour cycle identifiers, indicating either the 12-hour clock ("h12"), the Japanese 12-hour clock ("h11"), the 24-hour clock ("h23"), or the unused format "h24".
- `Intl.Locale.prototype.getNumberingSystems()`
  - : Returns an `Array` of numbering system identifiers available according to the locale's rules.
- `Intl.Locale.prototype.getTextInfo()`
  - : Returns the part indicating the ordering of characters `ltr` (left-to-right) or `rtl` (right-to-left).
- `Intl.Locale.prototype.getTimeZones()`
  - : Returns an `Array` of time zone identifiers, associated with the `Locale`.
- `Intl.Locale.prototype.getWeekInfo()`
  - : Returns [UTS 35's Week Elements](https://www.unicode.org/reports/tr35/tr35-dates.html#Date_Patterns_Week_Elements) according to the locale rules.
- `Intl.Locale.prototype.maximize()`
  - : Gets the most likely values for the language, script, and region of the locale based on existing values.
- `Intl.Locale.prototype.minimize()`
  - : Attempts to remove information about the locale that would be added by calling `maximize()`.
- `Intl.Locale.prototype.toString()`
  - : Returns the Locale's full locale identifier string.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/Locale. Licence: CC BY-SA 2.5, code examples CC0.
