# timeline-trigger-activation-range-start CSS property: Description

The `timeline-trigger-activation-range-start` property can be used to explicitly specify the start of a trigger's [activation range](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/timeline-trigger-activation-range#description). The value is specified as a timeline range, offset, or both.

A trigger's activation range is the range along the associated scrollport within which a [CSS scroll-triggered animation](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animation_triggers/Using_scroll-triggered_animations) trigger will activate. Activation occurs when the tracked element enters the _activation range_, and deactivation occurs when it leaves the _active range_.

The `normal` value sets the start of the activation range to the start of the default named range. This is equivalent to `cover 0%` for a [view progress timeline](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#view_progress_timelines) and `scroll 0%` for a [scroll progress timeline](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#scroll_progress_timelines).

Other `timeline-trigger-activation-range-start` property can be used to set:

- An offset from the `normal` range
  - : A `<length>` or `<percentage>` value specifies an offset from the beginning of the `normal` timeline, which again defaults to `cover 0%` for a view progress timeline source, and `scroll 0%` for a scroll progress timeline source. Negative values outset the start, resulting in a longer activation range. Positive values inset the start, making the activation range shorter.
- The start of a specific named range
  - : A `<timeline-range-name>` value specifies a `0%` offset along the named timeline range, which is either `cover`, `contain`, `entry`, `exit`, `entry-crossing`, `exit-crossing`, or `scroll`. See [Understanding timeline range names](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_range_names).
- An offset from a specific named range
  - : When both a `<timeline-range-name>` and `<length>` or `<percentage>` value are specified, the start is the beginning of the named range offset by the distance specified. Percentage values are relative to the length of the range specified. See [Setting insets using percentages](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timeline_insets#setting_insets_using_percentages).

The `timeline-trigger-activation-range-start` property, along with the `timeline-trigger-activation-range-end` property, can also be set using the `timeline-trigger-activation-range` shorthand, which in turn can be set using the `timeline-trigger` shorthand.

### Specifying multiple range start values

When multiple values are specified in a comma-separated `timeline-trigger-activation-range-start` declaration, each value applies to a timeline trigger in the order in which the names appear in the `timeline-trigger-name` property. When the number of triggers and `timeline-trigger-activation-range-start` property values do not match, they are applied in the same way as [multiple animation property values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Using#setting_multiple_animation_property_values):

- If the number of `timeline-trigger-activation-range-start` values exceeds the number of `timeline-trigger-name` values, the excess range values are discarded.
- If the number of trigger names is greater than the number of ranges, the `timeline-trigger-activation-range-start` values are cycled until every `timeline-trigger-name` value has a `timeline-trigger-activation-range-start` value set.
- If multiple `timeline-trigger-name` values are set, but only one `timeline-trigger-activation-range-start` value is set, that `timeline-trigger-activation-range-start` value will apply to all the `timeline-trigger-name`s.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/timeline-trigger-activation-range-start. Licence: CC BY-SA 2.5, code examples CC0.
