# MediaTrackConstraints

The **`MediaTrackConstraints`** dictionary is used to describe a set of media capabilities and the value or values each can take on.

A constraints dictionary is passed into the `applyConstraints()` method of the `MediaStreamTrack` interface to allow a script to establish a set of exact (required) values or ranges and/or preferred values or ranges of values for the track.

The most recently-requested set of custom constraints can be retrieved by calling `getConstraints()`.

Objects of this type may also be passed to:

- The `MediaDevices.getUserMedia()` method, to specify constraints on a media stream requested from hardware such as a camera or microphone.

- The `MediaDevices.getDisplayMedia()` method, to specify constraints on a media stream requested from a screen or window capture.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaTrackConstraints. Licence: CC BY-SA 2.5, code examples CC0.
