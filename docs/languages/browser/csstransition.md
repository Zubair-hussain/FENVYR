# CSSTransition

The **`CSSTransition`** interface of the `Web Animations API` represents an `Animation` object used for a [CSS Transition](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions).

## Instance properties

_This interface inherits properties from its parent, `Animation`._

- `CSSTransition.transitionProperty` (read-only)
  - : Returns the transition CSS property name as a string.

## Instance methods

_This interface inherits methods from its parent, `Animation`._

No specific methods.

## Examples

### Inspecting the returned CSSTransition

The transition in the following example changes the width of the box on hover. Calling `Element.getAnimations()` returns an array of all `Animation` objects. In our case this returns a `CSSTransition` object, representing the animation created.

```css
.box {
  background-color: #165baa;
  color: white;
  width: 100px;
  height: 100px;
  transition: width 4s;
}

.box:hover {
  width: 200px;
}
```

```js
const item = document.querySelector(".box");
item.addEventListener("transitionrun", () => {
  let animations = document.querySelector(".box").getAnimations();
  console.log(animations[0]);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSTransition. Licence: CC BY-SA 2.5, code examples CC0.
