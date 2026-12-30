# timeline-trigger CSS property: Description

The `timeline-trigger` property can be used to set all the longhand properties used to create a [CSS scroll-triggered animation](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animation_triggers/Using_scroll-triggered_animations) trigger in a single declaration. Component properties not specified within the comma-separated list of `timeline-trigger` values are set to their default values.

### Shorthand property order

Because some of the component properties share value types, the order of those component properties within the shorthand is important. The values must be given in the specified order.

- `timeline-trigger-name`
- `timeline-trigger-source`
- `timeline-trigger-activation-range`
- `timeline-trigger-active-range`, preceded by a forward slash.

The `timeline-trigger-active-range` value can only be included if the `timeline-trigger-activation-range` value is included; the two values are separated by a slash (`/`).

For example:

```css
.trigger {
  timeline-trigger: --my-trigger view() entry / contain;
}
```

An element with this declaration set will have:

- An identifying `timeline-trigger-name` of `--my-trigger`.
- A `timeline-trigger-source` value of [`view()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#anonymous_view_progress_timeline_the_view_function), which selects the element's nearest ancestor scrolling element to define its timeline trigger.
- An activation range of `entry`, meaning that the trigger will activate when its tracked element moves into the [`entry`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#entry) range. This is the range between the element's start edge crossing the scrollport's end edge and the element's end edge crossing the scrollport's end edge.
- An active range of `contain`, meaning that once activated, the trigger will stay active until its tracked element leaves the [`contain`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#entry) range: the range in which any part of the tracked element is visible in the scrollport.

To trigger an animated element via the previously described trigger, reference the `timeline-trigger-name` in the animated element's `animation-trigger` property. Set both the `timeline-trigger` and `animation-trigger` properties on the animated element to enable it to create its own trigger.

### The `none` value

The `none` keyword specifies that the element does not create a scroll-triggered animation trigger. Setting `none` is equivalent to setting `none auto normal / normal`, which effectively resets all four equivalent longhand properties to their default values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/timeline-trigger. Licence: CC BY-SA 2.5, code examples CC0.
