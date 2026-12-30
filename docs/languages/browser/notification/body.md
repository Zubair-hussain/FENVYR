# Notification: body property

The **`body`** read-only property of the
`Notification` interface indicates the body string of the notification, as
specified in the `body` option of the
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

  console.log(n.body);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/body. Licence: CC BY-SA 2.5, code examples CC0.
