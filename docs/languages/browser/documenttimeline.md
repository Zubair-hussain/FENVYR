# DocumentTimeline

The **`DocumentTimeline`** interface of the [Web Animations API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Animations_API) represents animation timelines, including the default document timeline (accessed via `Document.timeline`).

## Constructor

- `DocumentTimeline()`
  - : Creates a new `DocumentTimeline` object associated with the active document of the current browsing context.

## Instance properties

_This interface inherits its property from its parent, `AnimationTimeline`._

- `AnimationTimeline.currentTime` (read-only)
  - : Returns the time value in milliseconds for this timeline or `null` if it is inactive.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DocumentTimeline. Licence: CC BY-SA 2.5, code examples CC0.
