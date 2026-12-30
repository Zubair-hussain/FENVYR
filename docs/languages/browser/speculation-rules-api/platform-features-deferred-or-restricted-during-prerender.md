# Speculation Rules API: Platform features deferred or restricted during prerender

Because a prerendered page is opened in a hidden state, several APIs features that cause potentially intrusive behaviors are not activated in this state, and are instead **deferred** until the page is activated. Other web platform features that are problematic when prerendering are restricted altogether. This section provides details of what features are deferred or restricted.

> [!NOTE]
> In the small number of cases where deferring and restricting are not possible, the prerender is canceled.

### Asynchronous API deferral

Deferring means that the API feature immediately returns a pending promise and then does nothing until page activation. After activation, the feature runs as normal and the promise is resolved or rejected as normal.

The following asynchronous features' results are deferred in prerendered documents until they are activated:

- [Audio Output Devices API](https://developer.mozilla.org/en-US/docs/Web/API/Audio_Output_Devices_API): `MediaDevices.selectAudioOutput()`
- [Background Fetch API](https://developer.mozilla.org/en-US/docs/Web/API/Background_Fetch_API): `BackgroundFetchManager.fetch()`
- [Broadcast Channel API](https://developer.mozilla.org/en-US/docs/Web/API/Broadcast_Channel_API): `BroadcastChannel.postMessage()`
- [Credential Management API](https://developer.mozilla.org/en-US/docs/Web/API/Credential_Management_API): `CredentialsContainer.create()`, `CredentialsContainer.get()`, `CredentialsContainer.store()`
- [Encrypted Media Extensions API](https://developer.mozilla.org/en-US/docs/Web/API/Encrypted_Media_Extensions_API): `Navigator.requestMediaKeySystemAccess()`
- [Gamepad API](https://developer.mozilla.org/en-US/docs/Web/API/Gamepad_API): `Navigator.getGamepads()`, `gamepadconnected` event, `gamepaddisconnected` event
- [Geolocation API](https://developer.mozilla.org/en-US/docs/Web/API/Geolocation_API): `Geolocation.getCurrentPosition()`, `Geolocation.watchPosition()`, `Geolocation.clearWatch()`
- `HTMLMediaElement` API: The playback position will not advance while the containing document is prerendering
- [Idle Detection API](https://developer.mozilla.org/en-US/docs/Web/API/Idle_Detection_API): `IdleDetector.start()`
- [Media Capture and Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Media_Capture_and_Streams_API): `MediaDevices.getUserMedia()` (and the legacy `Navigator.getUserMedia()` version), `MediaDevices.enumerateDevices()`
- [Notifications API](https://developer.mozilla.org/en-US/docs/Web/API/Notifications_API): `Notification()` constructor, `Notification.requestPermission()`
- [Push API](https://developer.mozilla.org/en-US/docs/Web/API/Push_API): `PushManager.subscribe()`
- [Screen Orientation API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Orientation_API): `ScreenOrientation.lock()`, `ScreenOrientation.unlock()`
- [Sensor APIs](https://developer.mozilla.org/en-US/docs/Web/API/Sensor_APIs): `Sensor.start()`
- [Service Worker API](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API): `ServiceWorker.postMessage()`, `ServiceWorkerContainer.register()`, `ServiceWorkerRegistration.update()`, `ServiceWorkerRegistration.unregister()`
- [Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API): `StorageManager.persist()`
- [Web Audio API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API): `AudioContext`s are not allowed to start while the containing document is prerendering
- [Web Bluetooth API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Bluetooth_API): `Bluetooth.getDevices()`, `Bluetooth.requestDevice()`
- [WebHID API](https://developer.mozilla.org/en-US/docs/Web/API/WebHID_API): `HID.getDevices()`, `HID.requestDevice()`
- [Web Locks API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Locks_API): `LockManager.query()`, `LockManager.request()`
- [Web MIDI API](https://developer.mozilla.org/en-US/docs/Web/API/Web_MIDI_API): `Navigator.requestMIDIAccess()`
- [Web NFC API](https://developer.mozilla.org/en-US/docs/Web/API/Web_NFC_API): `NDefReader.write()`, `NDefReader.scan()`
- [Web Serial API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Serial_API): `Serial.getPorts()`, `Serial.requestPort()`
- [Web Speech API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API): `SpeechRecognition.abort()`, `SpeechRecognition.start()`, `SpeechRecognition.stop()`, `SpeechSynthesis.cancel()`, `SpeechSynthesis.pause()`, `SpeechSynthesis.resume()`, `SpeechSynthesis.speak()`
- [WebUSB API](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API): `USB.getDevices()`, `USB.requestDevice()`
- [WebXR Device API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API): `XRSystem.requestSession()`

### Implicitly restricted APIs

The following features will automatically fail or no-op in documents that are not activated.

APIs that require transient activation or sticky activation:

- Confirmation dialogs generated by the `beforeunload` event
- The firing of any events in the [Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API).
- [File System API](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API): `Window.showDirectoryPicker()`, `Window.showOpenFilePicker()`, `Window.showSaveFilePicker()`
- [Fullscreen API](https://developer.mozilla.org/en-US/docs/Web/API/Fullscreen_API): `Element.requestFullscreen()`
- [Idle Detection API](https://developer.mozilla.org/en-US/docs/Web/API/Idle_Detection_API): `IdleDetector.requestPermission()`
- [Keyboard API](https://developer.mozilla.org/en-US/docs/Web/API/Keyboard_API): `Keyboard.lock()` (which requires fullscreen)
- [Payment Request API](https://developer.mozilla.org/en-US/docs/Web/API/Payment_Request_API): `PaymentRequest.show()`
- [Presentation API](https://developer.mozilla.org/en-US/docs/Web/API/Presentation_API): `PresentationRequest.start()`
- [Pointer Lock API](https://developer.mozilla.org/en-US/docs/Web/API/Pointer_Lock_API): `Element.requestPointerLock()`
- [Screen Capture API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Capture_API): `MediaDevices.getDisplayMedia()`
- [Web Share API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Share_API): `Navigator.share()`
- `Window.open()`

APIs that require the containing document to be focused:

- [Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API): `Clipboard.read()`, `Clipboard.readText()`, `Clipboard.write()`, `Clipboard.writeText()`

APIs that require the containing document's `Document.visibilityState` to be `"visible"`:

- [Picture-in-Picture API](https://developer.mozilla.org/en-US/docs/Web/API/Picture-in-Picture_API): `HTMLVideoElement.requestPictureInPicture()` (requires the containing document's visibility state to be `"visible"`, _or_ transient activation)
- [Screen Wake Lock API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Wake_Lock_API): `WakeLock.request()`

### Other restricted features

- Download links, i.e., `<a>` and `<area>` elements with the `download` attribute, will have their downloads delayed until prerendering has finished.
- No cross-site navigations: Any prerendering document that navigates to a different site will be immediately discarded before a request to that other site is sent.
- Restricted URLs: Prerendering documents cannot host non-HTTP(S) top-level URLs. Including the following URL types will cause the prerender to be immediately discarded:
  - [`javascript:` URLs](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/javascript)
  - [`data:` URLs](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/data)
  - [`blob:` URLs](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/blob)
  - `about:` URLs, including `about:blank` and `about:srcdoc`
- Session storage: `Window.sessionStorage` can be used, but the behavior is very specific, to avoid breaking sites that expect only one page to access the tab's session storage at a time. A prerendered page therefore starts out with a clone of the tab's session storage state from when it was created. Upon activation, the prerendered page's storage clone is discarded, and the tab's main storage state is used instead. Pages that use session storage can use the `prerenderingchange` event to detect when this storage swap occurs.
- `Window.print()`: Any calls to this method are ignored.
- "Simple dialog methods" are restricted as follows:
  - `Window.alert()` immediately returns without showing a dialog.
  - `Window.confirm()` immediately returns `false` without showing a dialog.
  - `Window.prompt()` immediately returns an empty string (`""`) without showing a dialog.
- Dedicated/shared worker scripts are loaded, but their execution is deferred until the prerendered document is activated.
- Cross-origin `<iframe>` loads are delayed while prerendering until after the page is activated.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Speculation_Rules_API. Licence: CC BY-SA 2.5, code examples CC0.
