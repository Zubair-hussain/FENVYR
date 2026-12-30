# Notification: Notification() constructor: Examples

For more examples, see the `Notification` page and [Using the Notifications API](https://developer.mozilla.org/en-US/docs/Web/API/Notifications_API/Using_the_Notifications_API).

### Basic example

This is a basic example that shows a notification if permission is already granted.
This will not work on mobile devices.

```js
if (Notification.permission === "granted") {
  const notification = new Notification("Hi there!");
}
```

### Using Notification() as a fallback

This example shows a more robust approach that allows showing notifications on both desktop and mobile devices.

First we check if `Notification` is supported, and if permission has been granted, returning early if either condition is not met.
We then check if there is an active service worker.
If so, we use it to call `ServiceWorkerRegistration.showNotification()`; if not, we fall back to calling the constructor.

```js
async function showNotification(title, options = {}) {
  if (!("Notification" in window)) return;
  if (Notification.permission !== "granted") return;

  // Only use SW if one is already active — don't hang waiting
  const swReg = navigator.serviceWorker?.controller
    ? await navigator.serviceWorker.getRegistration()
    : null;

  if (swReg) {
    await swReg.showNotification(title, options);
  } else {
    new Notification(title, options);
  }
}
```

Note that this will still throw an error on a mobile device if the page does not have a service worker ready.
Depending on your application, you might wrap this code in a `try...catch` block.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/Notification. Licence: CC BY-SA 2.5, code examples CC0.
