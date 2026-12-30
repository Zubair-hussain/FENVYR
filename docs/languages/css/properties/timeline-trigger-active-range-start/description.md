# timeline-trigger-active-range-start CSS property: Description

The `timeline-trigger-active-range-start` property can be used to explicitly set the start of a trigger's [active range](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/timeline-trigger-active-range#description) to a value equal to or preceding the `timeline-trigger-activation-range-start`, which specifies the start of the trigger's activation range.

The _active range_ is the range in which a trigger remains activated once activation has occurred. Activation occurs when the tracked element enters the _activation range_, and deactivation occurs when it leaves the _active range_. By default, the active range starts where the activation range starts. This property creates a buffer zone and is used to prevent premature resetting when a user scrolls back and forth across the activation's starting point. Only when a tracked element moves out of the _active range_ does the trigger become inactive.

The default value of `timeline-trigger-active-range-start` is `auto`, which sets the value to the same named range and offset as the `timeline-trigger-activation-range-start`. When specified as a timeline range, offset, or both, this property sets the start of the active range to a point that is independent of the `timeline-trigger-activation-range-start` value. If the range start position doesn't extend the activation range, it has no effect.

The value of `normal` sets the start of the active range to the start of the default named range, resolving to either [`cover 0%`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#cover) for a view progress timeline (the `timeline-trigger-source` is set to a [`view()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation-timeline/view) function) or [`scroll 0%`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#scroll) for a scroll progress timeline (the `timeline-trigger-source` is set to a [`scroll()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation-timeline/scroll) function).

Other values of the `timeline-trigger-active-range-start` property can be used to set:

- An offset from the `normal` range
  - : A `<length>` or `<percentage>` value specifies an offset from the beginning of the `normal` timeline of [`cover`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#cover) or [`scroll`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#scroll). Negative values outset the start, resulting in a longer active range. Positive values inset the start of the active range, making it shorter.
- The start of a specific named range
  - : A `<timeline-range-name>` value specifies a `0%` offset along the named timeline range, which is either `cover`, `contain`, `entry`, `exit`, `entry-crossing`, `exit-crossing`, or `scroll`. See [Understanding timeline range names](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_range_names).
- An offset from a specific named range
  - : When both a `<timeline-range-name>` and `<length>` or `<percentage>` value are specified, the start is offset by the distance specified from the start of the named range. Percentage values are relative to the range specified. See [Setting insets using percentages](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_insets#setting_insets_using_percentages).

The `timeline-trigger-active-range-start` property, along with the `timeline-trigger-active-range-end` property, can also be set using the `timeline-trigger-active-range` shorthand, which in turn can be set using the `timeline-trigger` shorthand.

### Specifying multiple range start values

When you specify multiple comma-separated values in a single `timeline-trigger-active-range-start` declaration, they apply to the timeline triggers in the order in which they appear in the `timeline-trigger-name` property. When the number of triggers and `timeline-trigger-active-range-start` property values do not match, they are applied in the same way as [multiple animation property values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Using#setting_multiple_animation_property_values).

For example, if multiple `timeline-trigger-name` values are set, but only a single `timeline-trigger-active-range-start` value is set, the `timeline-trigger-active-range-start` will apply to all the `timeline-trigger-name`s. If two or more `timeline-trigger-active-range-start` values are set, they will cycle between the `timeline-trigger-name`s until every timeline trigger has a `timeline-trigger-active-range-start` value set.

Consider these declarations:

```css
timeline-trigger-name: --my-trigger, --my-other-trigger, --another-trigger;
timeline-trigger-active-range-start:
  contain,
  entry 5%;
```

In this case, `--my-trigger` will use the `contain` range start and `--my-other-trigger` will use the `entry 5%` range start. As there are three names but only two range starts, the range starts are cycled, so the third trigger name, `--another-trigger`, will use the `contain` range start.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/timeline-trigger-active-range-start. Licence: CC BY-SA 2.5, code examples CC0.
