# Notification: Static properties

_Also inherits properties from its parent interface, `EventTarget`_.

- `Notification.permission` (read-only)
  - : A string representing the current permission to display notifications. Possible values are:
    - `denied` — The user refuses to have notifications displayed.
    - `granted` — The user accepts having notifications displayed.
    - `default` — The user choice is unknown and therefore the browser will act as if the value were denied.

- `Notification.maxActions` (read-only)
  - : The maximum number of actions supported by the device and the User Agent.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification. Licence: CC BY-SA 2.5, code examples CC0.
