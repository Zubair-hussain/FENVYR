# Intl.supportedValuesOf()

The **`Intl.supportedValuesOf()`** static method returns an array containing the supported calendar, collation, currency, numbering systems, or unit values supported by the implementation.

Duplicates are omitted and the array is sorted in ascending lexicographical order (or more precisely, using `Array.prototype.sort()` with an `undefined` compare function).

The method can be used to feature-test whether values are supported in a particular implementation and download a polyfill only if necessary.
It can also be used to build UIs that allow users to select their preferred localized values, for example when the UI is created from WebGL or server-side.

This method is locale-unaware: it is possible that certain identifiers are only supported or preferred in certain locales. If you want to determine the preferred values for a specific locale, you should use the `Intl.Locale` object, such as `Intl.Locale.prototype.getCalendars()`.

```js
console.log(Intl.supportedValuesOf("calendar"));
// Expected output: Array ["buddhist", "chinese", …]
console.log(Intl.supportedValuesOf("collation"));
// Expected output: Array ["compat", "dict", …]
console.log(Intl.supportedValuesOf("currency"));
// Expected output: Array ["AED", "AFN", …]
console.log(Intl.supportedValuesOf("numberingSystem"));
// Expected output: Array ["adlm", "ahom", …]
console.log(Intl.supportedValuesOf("timeZone"));
// Expected output: Array ["Africa/Abidjan", "Africa/Accra", …]
console.log(Intl.supportedValuesOf("unit"));
// Expected output: Array ["acre", "bit", …]

try {
  Intl.supportedValuesOf("someInvalidKey");
} catch (err) {
  console.log(err.toString());
  // Expected output (Firefox): 'RangeError: invalid key: "someInvalidKey"'
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/supportedValuesOf. Licence: CC BY-SA 2.5, code examples CC0.
