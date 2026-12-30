# Date() constructor: Description

### Reduced time precision

To offer protection against timing attacks and [fingerprinting](https://developer.mozilla.org/en-US/docs/Glossary/Fingerprinting), the precision of `new Date()` may be reduced depending on browser settings.

When a timestamp, date string, date object, or date component values are supplied to the constructor, the browser does not apply timer rounding to the supplied time.

When called without arguments, the constructor obtains the current time in the same way as `Date.now()`. It inherits the precision of that clock reading without introducing additional inaccuracy.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Date/Date. Licence: CC BY-SA 2.5, code examples CC0.
