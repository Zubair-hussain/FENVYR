# Using CSS scroll-triggered animations: Creating the trigger on the same element

In the previous example, the trigger was defined on the `<img>` element, and the `<figcaption>` was animated. It is possible to define the trigger on the animated element itself. Let's modify the previous example to create the trigger on the animated `<figcaption>` element.

The HTML is identical to the previous example. The CSS differs only in where the `timeline-trigger-*` properties are set.

This time, the `animation`, `animation-trigger`, `timeline-trigger-name`, and `timeline-trigger-source` properties are all set on the `<figcaption>` element — it will animate when it appears in the scrollport. In the previous example, the `<figcaption>` was the animated element and the `<img>` was the tracked element. Now the caption plays both roles.

```css
figcaption {
  animation: fade-in 1s ease-in both;
  animation-trigger: --t play-forwards play-backwards;
  timeline-trigger-name: --t;
  timeline-trigger-source: view();
}
```

The updated rendering looks like this:

In this case, the `<figcaption>` fades into view when it, rather than the image, first enters into the scrollport.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Animation_triggers/Using_scroll-triggered_animations. Licence: CC BY-SA 2.5, code examples CC0.
