# `animation` CSS property: Syntax

```css
/* Duration | easing-function | delay |
iteration-count | direction | fill-mode | play-state | name */
animation: 3s ease-in 1s 2 reverse both paused slide-in;

/* Duration | easing-function | delay | name */
animation: 3s linear 1s slide-in;

/* Duration | name */
animation: 3s slide-in;

/* Multiple animations */
animation:
  3s linear slide-in,
  3s ease-out 5s slide-out;
```

### Values

This property is specified as a comma-separated list of `<animation>` values, with each value being a space-separated list of the following values:

- `<keyframes-name>` or `none`
  - : The name of a `@keyframes` at-rules that specifies the animation to apply to an element. The initial value for `animation-name` is `none`.
- `<animation-duration>`
  - : Determines the length of time that an animation takes to complete one cycle. The value must be one of those available in `animation-duration`. The initial value is `0s`.
- `<easing-function>`
  - : Determines the type of transition. The value must be one of those available in `animation-timing-function`. The initial value is `ease`.
- `<animation-delay>`
  - : Determines the amount of time to wait from applying the animation to an element before beginning to perform the animation. The value must be one of those available in `animation-delay`. The initial value is `0s`.
- `<single-animation-direction>`
  - : The direction in which the animation is played. The value must be one of those available in `animation-direction`. The initial value for `animation-direction` is `normal`.
- `<single-animation-iteration-count>`
  - : The number of times the animation is played. The value must be one of those available in `animation-iteration-count`. The initial value for `animation-iteration-count` is `1`.
- `<single-animation-fill-mode>`
  - : Determines how styles should be applied to the animation's target before and after its execution. The value must be one of those available in `animation-fill-mode`. The initial value for `animation-fill-mode` is `none`.
- `<single-animation-play-state>`
  - : Determines whether the animation is playing or not. The value must be one of those available in `animation-play-state`. The initial value for `animation-play-state` is `running`.
- `<single-animation-timeline>`
  - : Determines the timeline used to control the progress of the animation. The value must be one of those available in `animation-timeline`. The initial value is `auto`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation. Licence: CC BY-SA 2.5, code examples CC0.
