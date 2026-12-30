# Scroll-driven animation timelines: What is scroll-driven animation?

The [CSS scroll-driven animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations) module defines properties that enable [CSS keyframe animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Using#defining_an_animation_sequence_using_keyframes) to be linked to scrolling.

### Timeline progression

Animations can be set to progress along a _scroll-based timeline_ instead of the default time-based document timeline, without needing JavaScript. CSS enables us to [define which animation timeline](#animation_timelines) to use, including animating elements by scrolling a scrollable element rather than by the passing of time.

### Performance benefits

CSS scroll-driven animations are performant. JavaScript scroll-driven animations require [`scroll`](https://developer.mozilla.org/en-US/docs/Web/API/Document/scroll_event) event listeners and `IntersectionObserver` objects on the main thread to track elements across the [scrollport](https://developer.mozilla.org/en-US/docs/Glossary/Scroll_container#scrollport). Any time you rely on the main thread to render effects with JavaScript, you run the risk of blocking the main thread, which can lead to an unresponsive page and a bad user experience, or jank.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines. Licence: CC BY-SA 2.5, code examples CC0.
