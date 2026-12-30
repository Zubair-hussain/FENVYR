# Notification: title property

The **`title`** read-only property of the
`Notification` interface indicates the title of the notification, as
specified in the `title` parameter of the
`Notification()` constructor.

## Value

A string.

## Examples

```js
function spawnNotification(theBody, theIcon, theTitle) {
  const options = {
    body: theBody,
    icon: theIcon,
  };

  const n = new Notification(theTitle, options);

  console.log(n.title);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/title. Licence: CC BY-SA 2.5, code examples CC0.
