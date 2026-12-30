# AnimationTimeline

The `AnimationTimeline` interface of the [Web Animations API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Animations_API) represents the timeline of an animation. This interface exists to define timeline features, inherited by other timeline types:

- `DocumentTimeline`
- `ScrollTimeline`
- `ViewTimeline`

## Instance properties

- `currentTime` (read-only)
  - : Returns the time value in milliseconds for this timeline or `null` if this timeline is inactive.
- `duration` (read-only)
  - : Returns the maximum value for this timeline or `null`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AnimationTimeline. Licence: CC BY-SA 2.5, code examples CC0.
