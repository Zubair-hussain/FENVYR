# Notification: Notification() constructor: Syntax

```js
new Notification(title)
new Notification(title, options)
```

### Parameters

- `title`
  - : Defines a title for the notification, which is shown at the top of the notification window.
- `options` (optional)
  - : An options object containing any custom settings that you want to apply to the notification.
    The possible options are:
    - `actions` (optional)
      - : Must be unspecified or an empty array.
        `actions` is only supported for [persistent notifications](https://developer.mozilla.org/en-US/docs/Web/API/Notifications_API#persistent_and_non-persistent_notifications) fired from a service worker using `ServiceWorkerRegistration.showNotification()`.
    - `badge` (optional)
      - : A string containing the URL of a small icon representing the web application itself.
        The badge is used by the platform when there is not enough space to display the full notification — for example, in a status bar.
        It should have less visual priority than the `icon` and `image` options.
        On Android, the badge should accommodate up to 4x display resolution (about 96×96px), and the image will be automatically masked to a monochrome silhouette.
    - `body` (optional)
      - : A string representing the body text of the notification, which is displayed below the title.
        The default is the empty string.
    - `data` (optional)
      - : Arbitrary data that you want associated with the notification.
        This can be of any [structured-clonable](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Structured_clone_algorithm#supported_types) data type.
        The default is `null`.
    - `dir` (optional)
      - : The direction in which to display the notification.
        It defaults to `auto`, which just adopts the browser's language setting behavior, but you can override that behavior by setting values of `ltr` and `rtl` (although most browsers seem to ignore these settings.)
    - `icon` (optional)
      - : A string containing the URL of a small image that reinforces the notification — for example, an app logo or a photo of the message sender.
        It is displayed alongside the notification title and body.
    - `image` (optional)
      - : A string containing the URL of a large image displayed as part of the notification's content body — for example, a news photo or product thumbnail.
        It has the highest visual priority of the three image options (`image`, `icon`, `badge`). See [Notifications with different images](https://developer.mozilla.org/en-US/docs/Web/API/ServiceWorkerRegistration/showNotification#notifications_with_different_images) for a comparison of these three image options.
    - `lang` (optional)
      - : The notification's language, as specified using a string representing a BCP 47 language tag.
        The default is the empty string.
    - `navigate` (optional) (experimental)
      - : A string containing a URL to navigate to when the user activates the notification.
        When set, the user agent navigates to this URL instead of firing the `click` event.
        The value is parsed relative to the base URL of the page.
        See `Notification.navigate` for more information.
    - `renotify` (optional)
      - : A boolean value specifying whether the user should be notified after a new notification replaces an old one.
        The default is `false`, which means they won't be notified.
        If `true`, `tag` must also be set.
    - `requireInteraction` (optional)
      - : Indicates that a notification should remain active until the user clicks or dismisses it, rather than closing automatically.
        The default value is `false`.
    - `silent` (optional)
      - : A boolean value specifying whether the notification should be silent, i.e., no sounds or vibrations should be issued regardless of the device settings.
        If set to `true`, the notification is silent; if set to `null` (the default value), the device's default settings are respected.
    - `tag` (optional)
      - : A string representing an identifying tag for the notification.
        The default is the empty string.
    - `timestamp` (optional)
      - : A timestamp, given as Unix time in milliseconds, representing the time associated with the notification.
        This could be in the past when a notification is used for a message that couldn't immediately be delivered because the device was offline, or in the future for a meeting that is about to start.
    - `vibrate` (optional)
      - : A [vibration pattern](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API#vibration_patterns) for the device's vibration hardware to emit with the notification.
        If specified, `silent` must not be `true`.

### Return value

An instance of the `Notification` object.

### Exceptions

- `TypeError`
  - : Thrown if:
    - The constructor is called within the `ServiceWorkerGlobalScope`.
    - The `actions` option is specified and is not empty.
    - The `silent` option is `true` and the `vibrate` option is specified.
    - The `renotify` option is `true` but the `tag` option is empty.
- `DataCloneError` `DOMException`
  - : Thrown if serializing the `data` option failed for some reason.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/Notification. Licence: CC BY-SA 2.5, code examples CC0.
