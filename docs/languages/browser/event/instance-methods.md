# Event: Instance methods

- `Event.composedPath()`
  - : Returns the event's path (an array of objects on which listeners will be invoked). This does not include nodes in shadow trees if the shadow root was created with its `ShadowRoot.mode` closed.
- `Event.preventDefault()`
  - : Cancels the event (if it is cancelable).
- `Event.stopImmediatePropagation()`
  - : For this particular event, prevent all other listeners from being called. This includes listeners attached to the same element as well as those attached to elements that will be traversed later (during the capture phase, for instance).
- `Event.stopPropagation()`
  - : Stops the propagation of events further along in the DOM.

### Deprecated methods

- `Event.initEvent()` (deprecated)
  - : Initializes the value of an Event created. If the event has already been dispatched, this method does nothing. Use the constructor (`Event()` instead).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Event. Licence: CC BY-SA 2.5, code examples CC0.
