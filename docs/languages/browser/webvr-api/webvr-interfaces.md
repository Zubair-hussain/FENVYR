# WebVR API: WebVR interfaces

- `VRDisplay`
  - : Represents any VR device supported by this API. It includes generic information such as device IDs and descriptions, as well as methods for starting to present a VR scene, retrieving eye parameters and display capabilities, and other important functionality.
- `VRDisplayCapabilities`
  - : Describes the capabilities of a `VRDisplay` — its features can be used to perform VR device capability tests, for example can it return position information.
- `VRDisplayEvent`
  - : Represents the event object of WebVR-related events (see the [window events](#window_events) listed below).
- `VRFrameData`
  - : Represents all the information needed to render a single frame of a VR scene; constructed by `VRDisplay.getFrameData()`.
- `VRPose`
  - : Represents the position state at a given timestamp (which includes orientation, position, velocity, and acceleration).
- `VREyeParameters`
  - : Provides access to all the information required to correctly render a scene for each given eye, including field of view information.
- `VRFieldOfView`
  - : Represents a field of view defined by 4 different degree values describing the view from a center point.
- `VRLayerInit`
  - : Represents a layer to be presented in a `VRDisplay`.
- `VRStageParameters`
  - : Represents the values describing the stage area for devices that support room-scale experiences.

### Extensions to other interfaces

The WebVR API extends the following APIs, adding the listed features.

#### Gamepad

- `Gamepad.displayId` (read-only)
  - : _Returns the `VRDisplay.displayId` of the associated `VRDisplay` — the `VRDisplay` that the gamepad is controlling the displayed scene of._

#### Navigator

- `Navigator.activeVRDisplays` (read-only)
  - : Returns an array containing every `VRDisplay` object that is currently presenting (`VRDisplay.isPresenting` is `true`).
- `Navigator.getVRDisplays()`
  - : Returns a promise that resolves to an array of `VRDisplay` objects representing any available VR displays connected to the computer.

#### Window events

- `vrdisplaypresentchange`
  - : Fired when the presenting state of a VR display changes — i.e., goes from presenting to not presenting or vice versa.
- `vrdisplayconnect`
  - : Fired when a compatible VR display has been connected to the computer.
- `vrdisplaydisconnect`
  - : Fired when a compatible VR display has been disconnected from the computer.
- `vrdisplayactivate`
  - : Fired when a display is able to be presented to.
- `vrdisplaydeactivate`
  - : Fired when a display can no longer be presented to.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebVR_API. Licence: CC BY-SA 2.5, code examples CC0.
