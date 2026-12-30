# Notification: renotify property

> This is experimental.

The **`renotify`** read-only property of the
`Notification` interface specifies whether the user should be notified
after a new notification replaces an old one, as specified in the `renotify`
option of the `Notification()` constructor.

## Value

A boolean value. `false` is the default; `true` makes
the notification renotify the user.

## Examples

The following snippet is intended to fire a notification that renotifies the user after
it has been replaced; a simple `options` object is created, and then the
notification is fired using the `Notification()` constructor.

```js
const options = {
  body: "Your code submission has received 3 new review comments.",
  renotify: true,
};

const n = new Notification("New review activity", options);

console.log(n.renotify); // true
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/renotify. Licence: CC BY-SA 2.5, code examples CC0.
