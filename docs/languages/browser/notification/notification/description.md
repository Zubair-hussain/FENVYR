# Notification: Notification() constructor: Description

The constructor creates a new `Notification` object instance, which represents a user notification.

You must get permission to display notifications using `Notification.requestPermission()`.
The permission may not be grantable, for example if the page is in private browsing mode.

This constructor throws a `TypeError` when called in nearly all mobile browsers, and this is unlikely to change, because web pages on mobile devices almost never "run in the background", which is the main use case for notifications.
Instead, you need to register a service worker and use `ServiceWorkerRegistration.showNotification()`.
See [Chrome issue #481856](https://crbug.com/481856) for more information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/Notification. Licence: CC BY-SA 2.5, code examples CC0.
