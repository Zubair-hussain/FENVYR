# Event: Instance properties

- `Event.bubbles` (read-only)
  - : A boolean value indicating whether or not the event bubbles up through the DOM.
- `Event.cancelable` (read-only)
  - : A boolean value indicating whether the event is cancelable.
- `Event.composed` (read-only)
  - : A boolean indicating whether or not the event can bubble across the boundary between the shadow DOM and the regular DOM.
- `Event.currentTarget` (read-only)
  - : A reference to the currently registered target for the event. This is the object to which the event is currently slated to be sent. It's possible this has been changed along the way through _retargeting_.
- `Event.defaultPrevented` (read-only)
  - : Indicates whether or not the call to `event.preventDefault()` canceled the event.
- `Event.eventPhase` (read-only)
  - : Indicates which phase of the event flow is being processed. It is one of the following numbers: `NONE`, `CAPTURING_PHASE`, `AT_TARGET`, `BUBBLING_PHASE`.
- `Event.isTrusted` (read-only)
  - : Indicates whether or not the event was initiated by the browser (after a user click, for instance) or by a script (using an event creation method, for example).
- `Event.srcElement` (read-only) (deprecated)
  - : An alias for the `Event.target` property. Use `Event.target` instead.
- `Event.target` (read-only)
  - : A reference to the object to which the event was originally dispatched.
- `Event.timeStamp` (read-only)
  - : A `DOMHighResTimeStamp` representing the time at which the event was created, measured in milliseconds relative to the relevant global object's time origin.
- `Event.type` (read-only)
  - : The name identifying the type of the event.

### Legacy and non-standard properties

- `Event.cancelBubble` (deprecated)
  - : A historical alias to `Event.stopPropagation()` that should be used instead. Setting its value to `true` before returning from an event handler prevents propagation of the event.
- `Event.explicitOriginalTarget` (not standard) (read-only)
  - : The explicit original target of the event.
- `Event.originalTarget` (not standard) (read-only)
  - : The original target of the event, before any retargetings.
- `Event.returnValue` (deprecated)
  - : A historical property still supported in order to ensure existing sites continue to work. Use `Event.preventDefault()` and `Event.defaultPrevented` instead.
- `Event.scoped` (read-only) (deprecated)
  - : A boolean value indicating whether the given event will bubble across through the shadow root into the standard DOM. Use `composed` instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Event. Licence: CC BY-SA 2.5, code examples CC0.
