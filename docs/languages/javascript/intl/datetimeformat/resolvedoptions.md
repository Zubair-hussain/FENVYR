# Intl.DateTimeFormat.prototype.resolvedOptions()

The **`resolvedOptions()`** method of `Intl.DateTimeFormat` instances returns a new object with properties reflecting the options computed during initialization of this `DateTimeFormat` object.

```js
const region = new Intl.DateTimeFormat("zh-CN", { timeZone: "UTC" });
const options = region.resolvedOptions();

console.log(options.locale);
// Expected output: "zh-CN"

console.log(options.calendar);
// Expected output: "gregory"

console.log(options.numberingSystem);
// Expected output: "latn"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/DateTimeFormat/resolvedOptions. Licence: CC BY-SA 2.5, code examples CC0.
