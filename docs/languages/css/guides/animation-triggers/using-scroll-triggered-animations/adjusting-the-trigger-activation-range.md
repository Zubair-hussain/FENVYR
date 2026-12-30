# Using CSS scroll-triggered animations: Adjusting the trigger activation range

In the previous examples, the trigger activates (`fade-in` starts) as soon as a block edge of the tracked element enters the scrollport at one edge, and deactivates (fade-out starts: `fade-in` is played backwards) when the tracked element has finished exiting the scrollport at the opposite edge. As a result, the fade out is never visible. This is because the default activation and active ranges (see `timeline-range-name`) when using `view()` as the `timeline-trigger-source` are both `cover`.

To make the fade out animation visible, we can offset the start and end of the activation range using the `timeline-trigger-activation-range-start` and `timeline-trigger-activation-range-end` properties, respectively, or the `timeline-trigger-activation-range` shorthand to set both values in a single declaration. Each of these properties can take the following values:

- The `normal` default value.
- A `length-percentage` value to specify a point along the default range.
- A `timeline-range-name` keyword specifying a named range.
- A `timeline-range-name` and a `<length-percentage>` to specify a point along the named range.

Percentages are relative to the length of the `<timeline-range-name>`, which resolves to `cover` for our [view progress timeline](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#view_progress_timelines). Had we set [`scroll()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#scroll_progress_timelines) as our `timeline-trigger-source`, the default `<timeline-range-name>` would have resolved to `scroll`. See [Timeline range names](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_range_names) to learn about the `<timeline-range-name>` values.

The following example will cause the trigger to activate `50%` of the way through the `entry` range (when `50%` of the tracked element has entered the scrollport via one of the scrollport's block edges) and deactivate `0%` of the way through the `exit` range (when `50%` of the tracked element has exited the scrollport's opposite block edge).

```css
timeline-trigger-activation-range: entry 50% exit 0%;
```

Let's apply this to our first example so you can see what the effect is. Our `img` declaration block is updated to the following:

```css
img {
  timeline-trigger-name: --t;
  timeline-trigger-source: view();
  timeline-trigger-activation-range: entry 50% exit 0%;
}
```

The updated rendering looks like this:

The animation of the `<figcaption>` is now a bit more useful — it only starts to fade into view when a significant portion of the `<img>` has entered the scrollport at its end edge, and it starts to fade out when the `<img>` has started to exit the scrollport at its start edge. When you scroll the content back down again, the trigger reactivates and the fade-in occurs again at the scrollport's start edge, and deactivation occurs again at the scrollport's end edge.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Animation_triggers/Using_scroll-triggered_animations. Licence: CC BY-SA 2.5, code examples CC0.
