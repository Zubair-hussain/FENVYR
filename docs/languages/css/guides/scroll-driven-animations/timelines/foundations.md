# Scroll-driven animation timelines: Foundations

Scroll-driven animations build upon [CSS animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations) and the [Web Animations API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Animations_API). Before creating scroll-driven animations, you must have an understanding of CSS `@keyframes` animations. See the [using CSS animations guide](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Using) to learn more.

In CSS, animations are created by attaching keyframe animations to an element using the `animation-name` property (or `animation` shorthand). By default, animations run on the default document timeline, moving from the `from` keyframe to the `to` keyframe as time passes by, with the animation lasting as long as the time defined by the `animation-duration` property value. When set to run on the default document timeline, animations play through to completion unless prevented from doing so, for example, by having the `animation-play-state` set to `paused` or by removing the `animation-name` from the element.

Scroll-driven animations are CSS animations that are not run on the default [DocumentTimeline](https://developer.mozilla.org/en-US/docs/Web/API/DocumentTimeline). Instead, they run on a scroll-progress or view-progress timeline, which is driven by the scrolling of an element's contents. There's a direct link between the user's scrolling action and the animation's progress along the `@keyframe` keyframes. As the user scrolls up, down, left, or right, the animation moves forward or backward through the keyframe progression. When scrolling is paused, the animation pauses, as if `animation-play-state` were set to `pause`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines. Licence: CC BY-SA 2.5, code examples CC0.
