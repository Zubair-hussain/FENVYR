# PointerEvent: Pointer event types

The `PointerEvent` interface has several event types. To determine which event fired, look at the event's `type` property.

> [!NOTE]
> It's important to note that in many cases, both pointer and mouse events get sent (in order to let non-pointer-specific code still interact with the user). If you use pointer events, you should call `preventDefault()` to keep the mouse event from being sent as well.

- `pointerover`
  - : This event is fired when a pointing device is moved into an element's hit test boundaries.
- `pointerenter`
  - : This event is fired when a pointing device is moved into the hit test boundaries of an element or one of its descendants, including as a result of a `pointerdown` event from a device that does not support hover (see `pointerdown`). This event type is similar to `pointerover`, but differs in that it does not bubble.
- `pointerdown`
  - : The event is fired when a pointer becomes _active_. For mouse, it is fired when the device transitions from no buttons pressed to at least one button pressed. For touch, it is fired when physical contact is made with the digitizer. For pen, it is fired when the stylus makes physical contact with the digitizer.

    > [!NOTE]
    > For touchscreen browsers that allow [direct manipulation](https://w3c.github.io/pointerevents/#dfn-direct-manipulation), a `pointerdown` event triggers [implicit pointer capture](https://w3c.github.io/pointerevents/#dfn-implicit-pointer-capture), which causes the target to capture all subsequent pointer events as if they were occurring over the capturing target. Accordingly, `pointerover`, `pointerenter`, `pointerleave`, and `pointerout` **will not fire** as long as this capture is set. The capture can be released manually by calling `element.releasePointerCapture` on the target element, or it will be implicitly released after a `pointerup` or `pointercancel` event.

- `pointermove`
  - : This event is fired when a pointer changes coordinates.
- `pointerrawupdate` (experimental)
  - : This event is fired when any of a pointer's properties change.
- `pointerup`
  - : This event is fired when a pointer is no longer _active_.
- `pointercancel`
  - : A browser fires this event if it concludes the pointer will no longer be able to generate events (for example the related device is deactivated).
- `pointerout`
  - : This event is fired for several reasons including: pointing device is moved out of the hit test boundaries of an element; firing the `pointerup` event for a device that does not support hover (see `pointerup`); after firing the `pointercancel` event (see `pointercancel`); when a pen stylus leaves the hover range detectable by the digitizer.
- `pointerleave`
  - : This event is fired when a pointing device is moved out of the hit test boundaries of an element. For pen devices, this event is fired when the stylus leaves the hover range detectable by the digitizer.
- `gotpointercapture`
  - : This event is fired when an element receives pointer capture.
- `lostpointercapture`
  - : This event is fired after pointer capture is released for a pointer.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PointerEvent. Licence: CC BY-SA 2.5, code examples CC0.
