# CSS easing functions

The **CSS easing functions** module defines easing functions, which provide a means to control the transformation of values. The functions defined include linear, cubic bezier, and step easing functions. These easing functions can be applied to animations and transitions.

Gradually increasing the speed at which an element moves can give the element a sense of weight as it appears to gather momentum. Easing functions enable you to control the rate of change. Cubic bezier easing functions can be used to produce intuitive user interface elements or convincing cartoon props that behave like their physical counterparts.

Alternatively, you may want an animation to move forward in distinct steps, to create robot-like movement, or the effect of a segmented wheel that rotates such that the segments always appear in the same position. For this, step easing functions can be used.

## Reference

### Functions

- `cubic-bezier()`
- `linear()`
- `steps()`

### data types

- `easing-function`
- [`<linear-easing-function>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/easing-function#linear-easing-function)
- [`<cubic-bezier-easing-function>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/easing-function#cubic-bezier-easing-function)
- [`<step-easing-function>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/easing-function#step-easing-function)

### Terms and glossary definitions

- Bézier curve
- Interpolation

## Guides

- [CSS value functions: easing functions](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions#easing_functions)
  - : The CSS statements that invoke special data processing or calculations to return a CSS value for a CSS property.

## Related concepts

- [CSS animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations) module
  - `animation-timing-function`
  - `animation` shorthand

- [CSS transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions) module
  - `transition-timing-function`
  - `transition` shorthand

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Easing_functions. Licence: CC BY-SA 2.5, code examples CC0.
