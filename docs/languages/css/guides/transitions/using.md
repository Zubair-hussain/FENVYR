# Using CSS transitions

**CSS transitions** provide a way to control animation speed when changing CSS properties. Instead of having property changes take effect immediately, you can cause the changes in a property to take place over a period of time. For example, if you change the color of an element from white to black, usually the change is instantaneous. With CSS transitions enabled, changes occur at time intervals that follow an acceleration curve, all of which can be customized.

Animations that involve transitioning between two states are often called _implicit transitions_ as the states in between the start and final states are implicitly defined by the browser.

![A CSS transition tells the browser to draw the intermediate states between the initial and final states, showing the user a smooth transitions.](transitionsprinciple.png)

CSS transitions let you decide which properties to animate (by [_listing them explicitly_](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transition-property)), when the animation will start (by setting a [_delay_](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transition-delay)), how long the transition will last (by setting a [_duration_](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transition-duration)), and how the transition will run (by defining an [_easing function_](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transition-timing-function), e.g., linearly or quick at the beginning, slow at the end).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Transitions/Using. Licence: CC BY-SA 2.5, code examples CC0.
