# AnimationEffect

The `AnimationEffect` interface of the [Web Animations API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Animations_API) is an interface representing animation effects.

`AnimationEffect` is an abstract interface and so isn't directly instantiable. However, concrete interfaces such as `KeyframeEffect` inherit from it, and instances of these interfaces can be passed to `Animation` objects for playing, and may also be used by [CSS Animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations) and [Transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions).

## Instance methods

- `AnimationEffect.getTiming()`
  - : Returns the object associated with the animation containing all the animation's timing values.
- `AnimationEffect.getComputedTiming()`
  - : Returns the calculated timing properties for this `AnimationEffect`.
- `AnimationEffect.updateTiming()`
  - : Updates the specified timing properties of this `AnimationEffect`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AnimationEffect. Licence: CC BY-SA 2.5, code examples CC0.
