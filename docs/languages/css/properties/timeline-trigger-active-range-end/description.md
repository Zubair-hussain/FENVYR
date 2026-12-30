# timeline-trigger-active-range-end CSS property: Description

The `timeline-trigger-active-range-end` property can be used to explicitly set the end of a trigger's [active range](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/timeline-trigger-active-range#description) to a value equal to or further along the timeline than the `timeline-trigger-activation-range-end`, which specifies the end of the trigger's activation range.

The _active range_ is the range within which a trigger remains activated once activation has occurred. Activation occurs when the tracked element enters the _activation range_ and deactivation occurs when it leaves the _active_ range. By default, the active range ends where the activation range ends. This property creates a buffer zone and is used to prevent premature resetting when a user scrolls back and forth across the activation range's endpoint. Only when a tracked element moves out of the active range does the trigger become inactive.

The default value of `timeline-trigger-active-range-end` is `auto`, which sets the value to the same named range and offset as the `timeline-trigger-activation-range-end`. When specified as a timeline range, offset, or both, this property sets the end of the active range to a point that is independent of the `timeline-trigger-activation-range-end` value. If the value doesn't extend the end of the activation range, it has no effect.

The value of `normal` sets the end of the active range to the end of the default named range, resolving to either [`cover 100%`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#cover) for a view progress timeline (the `timeline-trigger-source` is set to a [`view()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation-timeline/view) function) or [`scroll 100%`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/timeline-range-name#scroll) for a scroll progress timeline (the `timeline-trigger-source` is set to a [`scroll()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation-timeline/scroll) function).

Other values of the `timeline-trigger-active-range-end` property can be used to set:

- An offset from the `normal` range
  - : A `<length>` or `<percentage>` value specifies an offset from the beginning of the `normal` timeline, which again defaults to either `cover` or `scroll`. Negative values outset the end, resulting in a longer active range. Positive values inset the end of the active range, making it shorter.
- The end of a specific named range
  - : A `<timeline-range-name>` value specifies a `100%` offset from the start of the named timeline range, which is either `cover`, `contain`, `entry`, `exit`, `entry-crossing`, `exit-crossing`, or `scroll`. See [Understanding timeline range names](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_range_names).
- An offset from a specific named range
  - : When both a `<timeline-range-name>` and `<length>` or `<percentage>` value are specified, the end is offset by the distance specified from the start of the named range. Percentage values are relative to the range specified. See [Setting insets using percentages](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_insets#setting_insets_using_percentages).

If the value is set to a point prior to the end of the activation range, the value of the `timeline-trigger-activation-range-end` is used, as if the value were set to `auto`.

The `timeline-trigger-active-range-end` property, along with the `timeline-trigger-active-range-start` property, can also be set using the `timeline-trigger-active-range` shorthand, which in turn can be set using the `timeline-trigger` shorthand.

### Specifying multiple range end values

When you specify multiple comma-separated values in a single `timeline-trigger-active-range-end` declaration, they apply to the timeline triggers in the order in which they appear in the `timeline-trigger-name` property. When the number of triggers and `timeline-trigger-active-range-end` property values do not match, they are applied in the same way as [multiple animation property values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Using#setting_multiple_animation_property_values).

For example, if multiple `timeline-trigger-name` values are set, but only a single `timeline-trigger-active-range-end` value is set, the `timeline-trigger-active-range-end` will apply to all the `timeline-trigger-name`s. If two or more `timeline-trigger-active-range-end` values are set, they will cycle between the `timeline-trigger-name`s until every timeline trigger has a `timeline-trigger-active-range-end` value set.

Consider these declarations:

```css
timeline-trigger-name: --my-trigger, --my-other-trigger, --another-trigger;
timeline-trigger-active-range-end:
  110%,
  exit 300px;
```

In this case, `--my-trigger` will use the `110%` range end and `--my-other-trigger` will use the `exit 300px` range end. As there are three names but only two range ends, the range ends are cycled, so the third trigger name, `--another-trigger`, will use the `110%` range end.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/timeline-trigger-active-range-end. Licence: CC BY-SA 2.5, code examples CC0.
