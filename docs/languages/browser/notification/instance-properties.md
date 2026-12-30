# Notification: Instance properties

_Also inherits properties from its parent interface, `EventTarget`_.

- `Notification.actions` (read-only)
  - : The actions array of the notification as specified in the constructor's `options` parameter.
- `Notification.badge` (read-only)
  - : A string containing the URL of an image to represent the notification when there is not enough space to display the notification itself such as for example, the Android Notification Bar. On Android devices, the badge should accommodate devices up to 4x resolution, about 96 by 96 px, and the image will be automatically masked.
- `Notification.body` (read-only)
  - : The body string of the notification as specified in the constructor's `options` parameter.
- `Notification.data` (read-only)
  - : Returns a structured clone of the notification's data.
- `Notification.dir` (read-only)
  - : The text direction of the notification as specified in the constructor's `options` parameter.
- `Notification.icon` (read-only)
  - : The URL of the image used as an icon of the notification as specified in the constructor's `options` parameter.
- `Notification.image` (read-only) (experimental)
  - : The URL of an image to be displayed as part of the notification, as specified in the constructor's `options` parameter.
- `Notification.lang` (read-only)
  - : The language code of the notification as specified in the constructor's `options` parameter.
- `Notification.navigate` (read-only)
  - : The navigation URL of the notification. When set, activating the notification navigates to this URL instead of firing the `click` or `notificationclick` event.
- `Notification.renotify` (read-only) (experimental)
  - : Specifies whether the user should be notified after a new notification replaces an old one.
- `Notification.requireInteraction` (read-only)
  - : A boolean value indicating that a notification should remain active until the user clicks or dismisses it, rather than closing automatically.
- `Notification.silent` (read-only)
  - : Specifies whether the notification should be silent — i.e., no sounds or vibrations should be issued regardless of the device settings.
- `Notification.tag` (read-only)
  - : The ID of the notification (if any) as specified in the constructor's `options` parameter.
- `Notification.timestamp` (read-only) (experimental)
  - : Specifies the time at which a notification is created or applicable (past, present, or future).
- `Notification.title` (read-only)
  - : The title of the notification as specified in the first parameter of the constructor.
- `Notification.vibrate` (read-only) (deprecated) (not standard)
  - : Specifies a vibration pattern for devices with vibration hardware to emit.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification. Licence: CC BY-SA 2.5, code examples CC0.
