# Date.prototype.toLocaleDateString()

The **`toLocaleDateString()`** method of `Date` instances returns a string with a language-sensitive representation of the date portion of this date in the local timezone. In implementations with [`Intl.DateTimeFormat` API](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/DateTimeFormat) support, this method delegates to `Intl.DateTimeFormat`.

Every time `toLocaleDateString` is called, it has to perform a search in a big database of localization strings, which is potentially inefficient. When the method is called many times with the same arguments, it is better to create an `Intl.DateTimeFormat` object and use its `format()` method, because a `DateTimeFormat` object remembers the arguments passed to it and may decide to cache a slice of the database, so future `format` calls can search for localization strings within a more constrained context.

```js
const event = new Date(Date.UTC(2012, 11, 20, 3, 0, 0));
const options = {
  weekday: "long",
  year: "numeric",
  month: "long",
  day: "numeric",
};

console.log(event.toLocaleDateString("de-DE", options));
// Expected output (varies according to local timezone): "Donnerstag, 20. Dezember 2012"

console.log(event.toLocaleDateString("ar-EG", options));
// Expected output (varies according to local timezone): "الخميس، ٢٠ ديسمبر ٢٠١٢"

console.log(event.toLocaleDateString(undefined, options));
// Expected output (varies according to local timezone and default locale): "Thursday, December 20, 2012"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Date/toLocaleDateString. Licence: CC BY-SA 2.5, code examples CC0.
