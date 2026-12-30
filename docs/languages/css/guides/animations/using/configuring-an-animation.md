# Using CSS animations: Configuring an animation

To create a CSS animation sequence, you style the element you want to animate with the `animation` property or its sub-properties. This lets you configure the timing, duration, and other details of how the animation sequence should progress. This does **not** configure the actual appearance of the animation, which is done using the `@keyframes` at-rule as described in the [Defining animation sequence using keyframes](#defining_an_animation_sequence_using_keyframes) section below.

The sub-properties of the `animation` property are:

- `animation-composition`
  - : Specifies the composite operation to use when multiple animations affect the same property simultaneously. This property is not part of the `animation` shorthand property.
- `animation-delay`
  - : Specifies the delay between an element loading and the start of an animation sequence and whether the animation should start immediately from its beginning or partway through the animation.
- `animation-direction`
  - : Specifies whether an animation's first iteration should be forward or backward and whether subsequent iterations should alternate direction on each run through the sequence or reset to the start point and repeat.
- `animation-duration`
  - : Specifies the length of time in which an animation completes one cycle.
- `animation-fill-mode`
  - : Specifies how an animation applies styles to its target before and after it runs.
    > [!NOTE]
    > In the case of animation [forwards](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation-fill-mode#forwards) fill mode, animated properties behave as if included in a set `will-change` property value. If a new stacking context was created during the animation, the target element retains the stacking context after the animation has finished.
- `animation-iteration-count`
  - : Specifies the number of times an animation should repeat.
- `animation-name`
  - : Specifies the name of the `@keyframes` at-rule describing an animation's keyframes.
- `animation-play-state`
  - : Specifies whether to pause or play an animation sequence.
- `animation-timeline`
  - : Specifies the timeline that is used to control the progress of a CSS animation.
- `animation-timing-function`
  - : Specifies how an animation transitions through keyframes by establishing acceleration curves.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Animations/Using. Licence: CC BY-SA 2.5, code examples CC0.
