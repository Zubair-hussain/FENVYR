# `view-timeline-inset` CSS property

The **`view-timeline-inset`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property is used to specify one or two values representing an adjustment to the position of the scrollport (see Scroll container for more details) in which the subject element of a _named view progress timeline_ animation is deemed to be visible. Put another way, this allows you to specify start and/or end inset (or outset) values that offset the position of the timeline.

This can be combined with or used instead of `animation-range` and its longhand properties, which can be used to set the attachment range of an animation along its timeline.
See [CSS scroll-driven animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations) for more details.

> [!NOTE]
> If the scroller element does not overflow its container in the axis dimension or if the overflow is hidden or clipped, no scroll progress timeline will be created.

The `view-timeline-inset`, `view-timeline-axis`, and `view-timeline-name` properties can also be set using the `view-timeline` shorthand property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/view-timeline-inset. Licence: CC BY-SA 2.5, code examples CC0.
