# Gamepad API

The **Gamepad API** is a way for developers to access and respond to signals from gamepads and other game controllers in a simple, consistent way. It contains three interfaces, two events and one specialist function, to respond to gamepads being connected and disconnected, and to access other information about the gamepads themselves, and what buttons and other controls are currently being pressed.

## Interfaces

- [`Gamepad`](https://developer.mozilla.org/en-US/docs/Web/API/Gamepad)
  - : Represents a gamepad/controller connected to the computer.
- [`GamepadButton`](https://developer.mozilla.org/en-US/docs/Web/API/GamepadButton)
  - : Represents a button on one of the connected controllers.
- [`GamepadEvent`](https://developer.mozilla.org/en-US/docs/Web/API/GamepadEvent)
  - : The event object representing events fired that are related to gamepads.

### Experimental Gamepad extensions

- [`GamepadHapticActuator`](https://developer.mozilla.org/en-US/docs/Web/API/GamepadHapticActuator)
  - : Represents hardware in the controller designed to provide haptic feedback to the user (if available), most commonly vibration hardware.
- [`GamepadPose`](https://developer.mozilla.org/en-US/docs/Web/API/GamepadPose)
  - : Represents the pose of a controller (e.g., position and orientation in 3D space) in the case of a [WebVR](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) controller. This is _not_ used by the newer [WebXR](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API) standard.

### Extensions to other interfaces

#### Navigator

- `Navigator.getGamepads()`
  - : An extension to the `Navigator` object that returns an array of `Gamepad` objects, one for each connected gamepad.

#### Window events

- `gamepadconnected`
  - : An event that will fire when a gamepad is connected.
- `gamepaddisconnected`
  - : An event that will fire when a gamepad is disconnected.

## Tutorials and guides

- [Using the Gamepad API](https://developer.mozilla.org/en-US/docs/Web/API/Gamepad_API/Using_the_Gamepad_API)
- [Implementing controls using the Gamepad API](https://developer.mozilla.org/en-US/docs/Games/Techniques/Controls_Gamepad_API)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Gamepad_API. Licence: CC BY-SA 2.5, code examples CC0.
