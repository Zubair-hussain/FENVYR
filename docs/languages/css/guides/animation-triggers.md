# CSS animation triggers

The **CSS animation triggers** module provides functionality to trigger standard time-based [CSS animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations) when a specific timeline trigger occurs.

**Scroll-triggered animations** allow you to control when a regular time-based animation starts, pauses, or stops based on when a trigger activates or deactivates, without using JavaScript. This could include when a scrolling element enters or leaves a [timeline range](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_insets).

These ranges normally come from [view progress timelines](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#view_progress_timelines), enabling, for example, an animation to start when an element enters a scrollport and pause when it leaves the scrollport. Properties let you change the timeline range and control the active and activation ranges. Triggers can specify different actions when entering versus exiting the timeline range, allowing control over animation playback.

The animation triggers module also defines **event triggers**. When supported, these will activate timeline-based animations when specific DOM events occur.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Animation_triggers. Licence: CC BY-SA 2.5, code examples CC0.
