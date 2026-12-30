# Intl.Locale: Instance properties

These properties are defined on `Intl.Locale.prototype` and shared by all `Intl.Locale` instances.

- `Intl.Locale.prototype.baseName`
  - : Returns basic, core information about the `Locale` in the form of a substring of the complete data string.
- `Intl.Locale.prototype.calendar`
  - : Returns the part of the `Locale` that indicates the Locale's calendar type.
- `Intl.Locale.prototype.caseFirst`
  - : Returns whether upper case or lower case is sorted first in the locale's collation rules.
- `Intl.Locale.prototype.collation`
  - : Returns the collation type for the `Locale`, which is used to order strings according to the locale's rules.
- `Intl.Locale.prototype.constructor`
  - : The constructor function that created the instance object. For `Intl.Locale` instances, the initial value is the `Intl.Locale` constructor.
- `Intl.Locale.prototype.firstDayOfWeek`
  - : Returns the first day of the week specified for the locale.
- `Intl.Locale.prototype.hourCycle`
  - : Returns the time keeping format convention used by the locale.
- `Intl.Locale.prototype.language`
  - : Returns the language associated with the locale.
- `Intl.Locale.prototype.numberingSystem`
  - : Returns the numeral system used by the locale.
- `Intl.Locale.prototype.numeric`
  - : Returns whether the locale has special collation handling for numeric characters.
- `Intl.Locale.prototype.region`
  - : Returns the region of the world (usually a country) associated with the locale.
- `Intl.Locale.prototype.script`
  - : Returns the script used for writing the particular language used in the locale.
- `Intl.Locale.prototype.variants`
  - : Returns the variants subtags (such as different orthographies) associated with the locale.
- `Intl.Locale.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"Intl.Locale"`. This property is used in `Object.prototype.toString()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/Locale. Licence: CC BY-SA 2.5, code examples CC0.
