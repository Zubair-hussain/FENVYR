# `animation` CSS property: Description

The `animation` property is specified as one or more single animations, separated by commas. Each `animation` within the comma-separated list of animations sets the `animation-name`, `animation-duration`, `animation-timing-function`, `animation-delay`, `animation-iteration-count`, `animation-direction`, `animation-fill-mode`, `animation-play-state`, and `animation-timeline`. If any of the components are not included in an `animation` declaration, the component value is set to the component's initial value.

> [!NOTE]
> The `animation` shorthand property resets the `animation-range-start`, `animation-range-end` and `animation-trigger` properties to their initial values; `normal`, `normal` and `none`, respectively. These reset-only sub-properties cannot be set in the `animation` shorthand, and including them invalidates the entire declaration. Because the `animation` declaration sets each of these properties to their initial values, they must either be declared after any `animation` shorthand declarations or with greater [specificity](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Specificity).

### animation-name

The `<animation-name>` component of each animation is the name for the animation, which may be `none`, a `&lt;custom-ident&gt;`, or a `&lt;string&gt;`. The initial value of `animation-name` is `none`, meaning if no `animation-name` value is declared in the `animation` shorthand property, no animation is applied to any of the properties.

The order of other values within an animation definition is important for distinguishing an `animation-name` value from other values. If a value in the `animation` shorthand can be parsed as a value for an animation property other than `animation-name`, then the value will be applied to that property first and not to `animation-name`. For this reason, the recommended practice is to specify a value for `animation-name` as the last value in a list of values when using the `animation` shorthand; this holds true even when you specify multiple, comma-separated animations using the `animation` shorthand.

### Time values

Each animation can include zero, one, or two occurrences of the `&lt;time&gt;` value. The order of time values within each animation definition is important: the first value that can be parsed as a `&lt;time&gt;` is assigned to the `animation-duration`, and the second one is assigned to `animation-delay`.

When no `animation-duration` value is specified in the `animation` shorthand property, the duration defaults to `0s`. In this case, the animation will still occur (the [`animationStart`](https://developer.mozilla.org/en-US/docs/Web/API/Element/animationstart_event) and [`animationEnd`](https://developer.mozilla.org/en-US/docs/Web/API/Element/animationend_event) events will be fired), but no animation will be visible to the user.

### animation-timeline

If no `<animation-timeline>` is included in the `animation` shorthand, the shorthand declaration will reset any previously-declared `animation-timeline` values to `auto`, which sets the timeline to the default `documentTimeline`.

If an `<animation-timeline>` value is included, but the user-agent doesn't support `<animation-timeline>` values within the shorthand, the entire `animation` declaration is invalid and ignored. For this reason, when creating [CSS scroll-driven animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations), you need to declare the `animation-timeline` property after declaring any `animation` shorthand for it to take effect.

Alternatively, the `<animation-timeline>` can be set within the `animation` shorthand within a CSS `@supports` block, such as:

```css
@supports (animation: view()) {
  /* CSS for browsers supporting <animation-timeline> within `animation` shorthand */
}
```

### animation-fill-mode and new stacking contexts

In the case of the `animation-fill-mode` [forwards](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation-fill-mode#forwards) value, animated properties behave as if included in a set `will-change` property value. If a new stacking context is created during the animation, the target element retains the stacking context after the animation has finished.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation. Licence: CC BY-SA 2.5, code examples CC0.
