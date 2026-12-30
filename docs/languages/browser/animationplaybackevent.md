# AnimationPlaybackEvent

The AnimationPlaybackEvent interface of the [Web Animations API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Animations_API) represents animation events.

As animations play, they report changes to their `playState` through animation events.

## Constructor

- `AnimationPlaybackEvent()`
  - : Constructs a new `AnimationPlaybackEvent` object instance.

## Instance properties

- `AnimationPlaybackEvent.currentTime` (read-only)
  - : The current time of the animation that generated the event.
- `AnimationPlaybackEvent.timelineTime` (read-only)
  - : The time value of the timeline of the animation that generated the event.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AnimationPlaybackEvent. Licence: CC BY-SA 2.5, code examples CC0.
