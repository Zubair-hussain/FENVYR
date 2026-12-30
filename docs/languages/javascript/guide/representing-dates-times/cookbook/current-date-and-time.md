# Temporal cookbook: Current date and time

```js
const date = Temporal.Now.plainDateISO(); // Gets the current date
date.toString(); // returns the date in ISO 8601 date format

// If you additionally want the time:
Temporal.Now.plainDateTimeISO().toString(); // date and time in ISO 8601 format
```

Note that if you just want the date and not the time, you should use `Temporal.PlainDate`. If you want both, use `Temporal.PlainDateTime`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Representing_dates_times/Cookbook. Licence: CC BY-SA 2.5, code examples CC0.
