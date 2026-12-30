# Using CSS scroll-triggered animations: Scroll-triggered animation concepts

A common UI pattern involves triggering animations on a web page when the user scrolls to a certain place in the content, for example, to pull in additional UI elements or draw the user's attention to certain details.

CSS scroll-triggered animations enable defining scroll-based triggers that start and stop regular time-based [CSS animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations). You can define trigger positions inside a scroll container so that, when a tracked element reaches those positions within the scrollport, they toggle the play state of an animation applied to that element, or to a completely different element.

> [!NOTE]
> Scroll-triggered animations provide an alternative to using JavaScript features — such as frameworks or the [Intersection Observer API](https://developer.mozilla.org/en-US/docs/Web/API/Intersection_Observer_API) — to trigger animations on scroll. CSS scroll-triggered animations are more performant and, arguably, simpler to implement.

### Scroll-triggered versus scroll-driven animations

Scroll-triggered animations are similar to [CSS scroll-driven animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations), but they are different:

- Scroll-triggered animations are regular time-based animations that play when a trigger becomes active; they observe the `animation-delay` each time the animation starts, and always complete each iteration in the amount of time defined by the `animation-duration`, regardless of how fast the user scrolls.
- With scroll-driven animations, the normal, time-based animation timeline is replaced by a scroll-based timeline, meaning that the animation progresses forwards and backwards as you scroll towards the start and end of the content, respectively, with faster scrolling resulting in a faster animation. Scroll-driven animations ignore the `animation-duration` and `animation-delay` properties.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Animation_triggers/Using_scroll-triggered_animations. Licence: CC BY-SA 2.5, code examples CC0.
