# Permissions API: Concepts and usage

Historically different APIs handle their own permissions inconsistently — for example the [Notifications API](https://developer.mozilla.org/en-US/docs/Web/API/Notifications_API) provided its own methods for requesting permissions and checking permission status, whereas the [Geolocation API](https://developer.mozilla.org/en-US/docs/Web/API/Geolocation) did not.
The Permissions API provides the tools to allow developers to implement a consistent user experience for working with permissions.

The permissions from this API effectively aggregate all security restrictions for the context, including any requirement for an API to be used in a secure context, [Permissions-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Permissions-Policy) restrictions applied to the document, requirements for user interaction, and user prompts.
So, for example, if an API is restricted by permissions policy, the returned permission would be `denied` and the user would not be prompted for access.

The `permissions` property has been made available on the `Navigator` object, both in the standard browsing context and the worker context (`WorkerNavigator` — so permission checks are available inside workers), and returns a `Permissions` object that provides access to the Permissions API functionality.

Once you have this object you can then use the `Permissions.query()` method to return a promise that resolves with the `PermissionStatus` for a specific API.

### Requesting permission

If the permission status is `prompt`, the user must acknowledge a prompt to grant access to the feature.

The mechanism that triggers this prompt will depend on the specific API — it is not defined as part of the Permissions API.
Generally the trigger is code calling a method to access or open the feature, or that registers for notifications from the feature that will subsequently access it.

Note that not all features require a prompt.
Permission might be granted by a `Permission Policy`, implicitly by transient activation, or via some other mechanism.

### Revoking permission

Permission revocation is not managed by the API.
More specifically, a `Permissions.revoke()` method was proposed, but has since been removed from those browsers where it was implemented.

Users can manually remove permission for particular sites using browser settings:

- **Firefox**: _Hamburger Menu > Settings > Privacy & Security > Permissions_ (then select the **Settings** button for the permission of interest).
- **Chrome**: _Hamburger Menu > Settings > Show advanced settings_. In the _Privacy_ section, click _Content Settings_. In the resulting dialog, find the _Location_ section and select _Ask when a site tries to…_. Finally, click _Manage Exceptions_ and remove the permissions you granted to the sites you are interested in.

### Permission-aware APIs

Not all APIs' permission statuses can be queried using the Permissions API.
A non-exhaustive list of permission-aware APIs includes:

- [Background Synchronization API](https://developer.mozilla.org/en-US/docs/Web/API/Background_Synchronization_API): `background-sync` (should always be granted)
- [Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API#security_considerations): `clipboard-read`, `clipboard-write`
- [Compute Pressure API](https://developer.mozilla.org/en-US/docs/Web/API/Compute_Pressure_API): `compute-pressure`
- [Geolocation API](https://developer.mozilla.org/en-US/docs/Web/API/Geolocation_API#security_considerations): `geolocation`
- [Local Font Access API](https://developer.mozilla.org/en-US/docs/Web/API/Local_Font_Access_API): `local-fonts`
- [Local Network Access](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Local_network_access): `local-network`, `loopback-network`. The older `local-network-access` permission is still supported as an alias for the more granular equivalents.
- [Media Capture and Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Media_Capture_and_Streams_API): `microphone`, `camera`
- [Notifications API](https://developer.mozilla.org/en-US/docs/Web/API/Notifications_API): `notifications`
- [Web-based Payment Handler API](https://developer.mozilla.org/en-US/docs/Web/API/Web-Based_Payment_Handler_API): `payment-handler`
- [Progressive web app (PWA)](https://developer.mozilla.org/en-US/docs/Glossary/Progressive_web_apps) installation API (`Navigator.install()`): `web-app-installation`
- [Push API](https://developer.mozilla.org/en-US/docs/Web/API/Push_API): `push`
- [Screen Capture API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Capture_API): `captured-surface-control`, `display-capture`
- [Screen Wake Lock API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Wake_Lock_API): `screen-wake-lock`
- [Sensor APIs](https://developer.mozilla.org/en-US/docs/Web/API/Sensor_APIs): `accelerometer`, `gyroscope`, `magnetometer`, `ambient-light-sensor`
- [Storage Access API](https://developer.mozilla.org/en-US/docs/Web/API/Storage_Access_API): `storage-access`, `top-level-storage-access`
- [Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API): `persistent-storage`
- [Web Bluetooth API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Bluetooth_API): `bluetooth`
- [Web MIDI API](https://developer.mozilla.org/en-US/docs/Web/API/Web_MIDI_API): `midi`
- [Web Periodic Background Synchronization API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Periodic_Background_Synchronization_API): `periodic-background-sync`
- [Window Management API](https://developer.mozilla.org/en-US/docs/Web/API/Window_Management_API): `window-management`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Permissions_API. Licence: CC BY-SA 2.5, code examples CC0.
