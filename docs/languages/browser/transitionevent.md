# TransitionEvent

The **`TransitionEvent`** interface represents events providing information related to [transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions/Using).

## Constructor

- `TransitionEvent()`
  - : Creates a `TransitionEvent` event with the given parameters.

## Instance properties

_Also inherits properties from its parent `Event`_.

- `TransitionEvent.animation` (read-only)
  - : A `CSSTransition` read-only property containing the animation associated with the event.
- `TransitionEvent.propertyName` (read-only)
  - : A string containing the name CSS property associated with the transition.
- `TransitionEvent.elapsedTime` (read-only)
  - : A `float` giving the amount of time the transition has been running, in seconds, when this event fired. This value is not affected by the `transition-delay` property.
- `TransitionEvent.pseudoElement` (read-only)
  - : A string, starting with `::`, containing the name of the [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) the animation runs on. If the transition doesn't run on a pseudo-element but on the element, an empty string: `''`.

## Types of `TransitionEvent`

- `transitioncancel`
  - : An `Event` fired when a [CSS transition](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions) has been canceled.
- `transitionend`
  - : An `Event` fired when a [CSS transition](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions) has finished playing.
- `transitionrun`
  - : An `Event` fired when a [CSS transition](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions) is created (i.e., when it is added to a set of running transitions), though not necessarily started.
- `transitionstart`
  - : An `Event` fired when a [CSS transition](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions) has started transitioning.

## Instance methods

_Also inherits methods from its parent `Event`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/TransitionEvent. Licence: CC BY-SA 2.5, code examples CC0.
