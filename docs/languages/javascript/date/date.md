# Date() constructor

The **`Date()`** constructor creates `Date` objects. When called as a function, it returns a string representing the current time.

```js
const date1 = new Date("December 17, 1995 03:24:00");
// Sun Dec 17 1995 03:24:00 GMT...

const date2 = new Date("1995-12-17T03:24:00");
// Sun Dec 17 1995 03:24:00 GMT...

console.log(date1.getTime() === date2.getTime());
// Expected output: true
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Date/Date. Licence: CC BY-SA 2.5, code examples CC0.
