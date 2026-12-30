# Element: animate() method: Syntax

```js
animate(keyframes, options)
```

### Parameters

- `keyframes`
  - : Either an array of keyframe objects, **or** a keyframe object whose
    properties are arrays of values to iterate over. See [Keyframe Formats](https://developer.mozilla.org/en-US/docs/Web/API/Web_Animations_API/Keyframe_Formats) for more details.
- `options`
  - : Either an **integer representing the animation's duration** (in
    milliseconds), **or** an Object containing one or more timing properties described in the [`KeyframeEffect()` options parameter](https://developer.mozilla.org/en-US/docs/Web/API/KeyframeEffect/KeyframeEffect#parameters) and/or the following options:
    - `id` (optional)
      - : A property unique to `animate()`: A string with which to reference the animation.
    - `rangeEnd` (optional)
      - : Specifies the end of an animation's attachment range along its timeline, i.e., where along the timeline an animation will end. The JavaScript equivalent of the CSS `animation-range-end` property. `rangeEnd` can take several different value types, as follows:
        - A string that can be `normal` (meaning no change to the animation's attachment range), a CSS `length-percentage` representing an offset, a `<timeline-range-name>`, or a `<timeline-range-name>` with a `<length-percentage>` following it. For example: `"normal"`, `"entry"`, or `"cover 100%"`.

          See `animation-range` for a detailed description of the available values. Also check out the [View Timeline Ranges Visualizer](https://scroll-driven-animations.style/tools/view-timeline/ranges/), which shows exactly what the different values mean in an easy visual format.

        - An object containing `rangeName` (a string) and `offset` (a `CSSNumericValue`) properties representing a `<timeline-range-name>` and `<length-percentage>`, as described in the previous bullet. For example: `{ rangeName: "entry", offset: CSS.percent("100") }`.
        - A `CSSNumericValue` representing an offset, for example: `CSS.percent("100")`.

    - `rangeStart` (optional)
      - : Specifies the start of an animation's attachment range along its timeline, i.e., where along the timeline an animation will start. The JavaScript equivalent of the CSS `animation-range-start` property. `rangeStart` can take the same value types as `rangeEnd`.
    - `timeline` (optional)
      - : A property unique to `animate()`: The `AnimationTimeline` to associate with the animation. Defaults to `Document.timeline`. The JavaScript equivalent of the CSS `animation-timeline` property.

### Return value

Returns an `Animation`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/animate. Licence: CC BY-SA 2.5, code examples CC0.
