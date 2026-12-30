# TimeEvent

The **`TimeEvent`** interface, a part of [SVG SMIL](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/SVG_animation_with_SMIL) animation, provides specific contextual information associated with Time events.

## Instance properties

- `TimeEvent.detail` (read-only)
  - : A `long` that specifies some detail information about the Event, depending on the type of the event. For this event type, indicates the repeat number for the animation.
- `TimeEvent.view` (read-only)
  - : A WindowProxy that identifies the Window from which the event was generated.

## Instance methods

- `TimeEvent.initTimeEvent()`
  - : Initializes the value of a `TimeEvent` created using `Document.createEvent()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/TimeEvent. Licence: CC BY-SA 2.5, code examples CC0.
