# Notification: lang property

The **`lang`** read-only property of the
`Notification` interface indicates the language used in the notification,
as specified in the `lang` option of the
`Notification()` constructor.

The language itself is specified using a string representing a BCP 47 language tag.

## Value

A string specifying the language tag.

## Examples

The following snippet fires a notification; a simple `options` object is
created, then the notification is fired using the `Notification()`
constructor.

```js
const options = {
  body: "Your code submission has received 3 new review comments.",
  lang: "en-US",
};

const n = new Notification("New review activity", options);

console.log(n.lang); // "en-US"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/lang. Licence: CC BY-SA 2.5, code examples CC0.
