# Pointer events: Interfaces

The primary interface is the `PointerEvent` interface which has a `constructor` plus several event types and associated global event handlers.

The standard also includes some extensions to the `Element` and `Navigator` interfaces.

The following sub-sections contain short descriptions of each interface and property.

### PointerEvent interface

The `PointerEvent` interface extends the `MouseEvent` interface and has the following properties.

- `altitudeAngle` (read-only)
  - : Represents the angle between a transducer (a pointer or stylus) axis and the X-Y plane of a device screen.
- `azimuthAngle` (read-only)
  - : Represents the angle between the Y-Z plane and the plane containing both the transducer (a pointer or stylus) axis and the Y axis.
- `PointerEvent.persistentDeviceId` (read-only)
  - : A unique identifier for the pointing device generating the `PointerEvent`.
- `pointerId` (read-only)
  - : A unique identifier for the pointer causing the event.
- `width` (read-only)
  - : The width (magnitude on the X axis), in CSS pixels, of the contact geometry of the pointer.
- `height` (read-only)
  - : the height (magnitude on the Y axis), in CSS pixels, of the contact geometry of the pointer.
- `pressure` (read-only)
  - : the normalized pressure of the pointer input in the range of `0` to `1`, where `0` and `1` represent the minimum and maximum pressure the hardware is capable of detecting, respectively.
- `tangentialPressure` (read-only)
  - : The normalized tangential pressure of the pointer input (also known as barrel pressure or cylinder stress) in the range `-1` to `1`, where `0` is the neutral position of the control.
- `tiltX` (read-only)
  - : The plane angle (in degrees, in the range of `-90` to `90`) between the Y–Z plane and the plane containing both the pointer (e.g., pen stylus) axis and the Y axis.
- `tiltY` (read-only)
  - : the plane angle (in degrees, in the range of `-90` to `90`) between the X–Z plane and the plane containing both the pointer (e.g., pen stylus) axis and the X axis.
- `twist` (read-only)
  - : The clockwise rotation of the pointer (e.g., pen stylus) around its major axis in degrees, with a value in the range `0` to `359`.
- `pointerType` (read-only)
  - : Indicates the device type that caused the event (mouse, pen, touch, etc.).
- `isPrimary` (read-only)
  - : Indicates if the pointer represents the primary pointer of this pointer type.

### Event types and Global Event Handlers

The following event types use the `PointerEvent` interface:

- `pointerover`
  - : Fired when a pointer is moved into an element's [hit test](#hit_test) boundaries.
- `pointerenter`
  - : Fired when a pointer is moved into the [hit test](#hit_test) boundaries of an element or one of its descendants, including as a result of a `pointerdown` event from a device that does not support hover (see `pointerdown`).
- `pointerdown`
  - : Fired when a pointer becomes _active buttons state_.
- `pointermove`
  - : Fired when a pointer changes coordinates. This event is also used if the change in pointer state cannot be reported by other events.
- `pointerup`
  - : Fired when a pointer is no longer _active buttons state_.
- `pointercancel`
  - : A browser fires this event if it concludes the pointer will no longer be able to generate events (for example, if the related device is deactivated, or the browser decided to interpret the interaction as a pan/zoom instead). For information on how to control this behavior, see [the section on the `touch-action` CSS property](#touch-action_css_property) below.
- `pointerout`
  - : Fired for several reasons including: pointer is moved out of the [hit test](#hit_test) boundaries of an element; firing the pointerup event for a device that does not support hover (see `pointerup`); after firing the `pointercancel` event (see `pointercancel`); when a pen stylus leaves the hover range detectable by the digitizer.
- `pointerleave`
  - : Fired when a pointer is moved out of the [hit test](#hit_test) boundaries of an element. For pen devices, this event is fired when the stylus leaves the hover range detectable by the digitizer.
- `pointerrawupdate` (experimental)
  - : Fired when a pointer changes any properties that don't fire `pointerdown` or `pointerup` events.
- `gotpointercapture`
  - : Fired when an element receives pointer capture.
- `lostpointercapture`
  - : Fired after pointer capture is released for a pointer.
- `click`
  - : Fired when an element is activated, for example by pressing and releasing the primary pointer button or using the keyboard.
- `auxclick`
  - : Fired when a non-primary pointer button is pressed and released over an element.
- `contextmenu`
  - : Fired when the user attempts to open a context menu, for example by right-clicking or pressing the context menu key.

The `pointerdown`, `pointerup`, `pointermove`, `pointerover`, `pointerout`, `pointerenter`, and `pointerleave` events have similar semantics to their mouse event counterparts, but work with other pointing devices as well, such as pens and touchscreens.

The `click`, `auxclick`, and `contextmenu` events represent higher-level actions, such as activating an element or requesting a context menu. They are not limited to pointer input: for example, a keyboard can trigger `click` or `contextmenu` without any corresponding pointer movement or button press.

### Element extensions

There are three extensions to the `Element` interface:

- `hasPointerCapture()`
  - : Indicates whether the element on which it is invoked has pointer capture for the pointer identified by the given pointer ID.
- `releasePointerCapture()`
  - : Releases (stops) _pointer capture_ that was previously set for a specific pointer event.
- `setPointerCapture()`
  - : Designates a specific element as the _capture target_ of future pointer events.

### Navigator extension

The `Navigator.maxTouchPoints` property is used to determine the maximum number of simultaneous touch points that are supported at any single point in time.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Pointer_events. Licence: CC BY-SA 2.5, code examples CC0.
