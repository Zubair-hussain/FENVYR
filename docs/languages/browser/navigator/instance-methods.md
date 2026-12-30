# Navigator: Instance methods

_Doesn't inherit any methods._

- `Navigator.canShare()`
  - : Returns `true` if a call to `Navigator.share()` would succeed.
- `Navigator.clearAppBadge()`
  - : Clears a badge on the current app's icon and returns a `Promise` that resolves with `undefined`.
- `Navigator.deprecatedReplaceInURN()` (experimental)
  - : Substitutes specified strings inside the mapped URL corresponding to a given opaque URN or `FencedFrameConfig`'s internal `url` property. This method has been made available as a temporary measure (hence "deprecated") to enable that substitution for fenced frame URLs, helping ad tech providers to migrate existing implementations across to [privacy sandbox](https://privacysandbox.google.com/) APIs.
- `Navigator.getAutoplayPolicy()` (experimental)
  - : Returns a value indicating whether the specified media element, audio context, or media feature "type" is allowed to autoplay.
- `Navigator.getBattery()`
  - : Returns a promise that resolves with a `BatteryManager` object that returns information about the battery charging status.
- `Navigator.getGamepads()`
  - : Returns an array of `Gamepad` objects, one for each gamepad connected to the device.
- `Navigator.getInstalledRelatedApps()` (experimental)
  - : Returns a promise that resolves with an array of objects representing any related native or [Progressive Web Applications](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps) that the user has installed.
- `Navigator.install()` (experimental)
  - : Instructs the browser to install a [progressive web app (PWA)](https://developer.mozilla.org/en-US/docs/Glossary/Progressive_web_apps).
- `Navigator.registerProtocolHandler()`
  - : Allows websites to register themselves as a possible handler for a given protocol.
- `Navigator.requestMediaKeySystemAccess()`
  - : Returns a `Promise` for a MediaKeySystemAccess object.
- `Navigator.requestMIDIAccess()`
  - : Returns a `Promise` representing a request for access to MIDI devices on the user's system.
- `Navigator.sendBeacon()`
  - : Used to asynchronously transfer a small amount of data using HTTP from the User Agent to a web server.
- `Navigator.setAppBadge()`
  - : Sets a badge on the icon associated with this app and returns a `Promise` that resolves with `undefined`.
- `Navigator.share()`
  - : Invokes the native sharing mechanism of the current platform.
- `Navigator.vibrate()`
  - : Causes vibration on devices with support for it. Does nothing if vibration support isn't available.
- `Navigator.unregisterProtocolHandler()`
  - : Unregister a website that is a handler for a given protocol.

### Deprecated methods

- `Navigator.getUserMedia()` (deprecated)
  - : After having prompted the user for permission, returns the audio or video stream associated to a camera or microphone on the local computer.
- `Navigator.getVRDisplays()` (deprecated) (not standard)
  - : Returns a promise that resolves to an array of `VRDisplay` objects representing any available VR devices connected to the computer.
- `Navigator.javaEnabled()`
  - : Always returns false.
- `Navigator.taintEnabled()`
  - : Returns `false`. JavaScript taint/untaint functions removed in JavaScript 1.2.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator. Licence: CC BY-SA 2.5, code examples CC0.
