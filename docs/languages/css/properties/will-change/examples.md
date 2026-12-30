# `will-change` CSS property: Examples

### Basic usage

This example demonstrates the basic CSS application of the `will-change` property.

#### CSS

We use CSS to apply the `will-change` property to the `#element`, providing a hint to the browser that the `transform` and `opacity` property values will be animated or otherwise change in the near future.

```css
#element {
  will-change: transform, opacity;
}
```

### Via script

This example shows how to apply the `will-change` property when needed and remove optimizations when done using JavaScript, which is generally how `will-change` should be applied.

#### JavaScript

We use JavaScript to add the `will-change` property to `#element` when the element is hovered over by using the `mouseenter` event. Setting `will-change` to `transform, opacity` tells the browser to optimize for changes to the `transform` and `opacity` properties. When the `animationend` event occurs, our script sets the value to `auto`.

```js
const el = document.getElementById("element");

el.addEventListener("mouseenter", hintBrowser);
el.addEventListener("animationEnd", removeHint);

function hintBrowser() {
  this.style.willChange = "transform, opacity";
}

function removeHint() {
  this.style.willChange = "auto";
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/will-change. Licence: CC BY-SA 2.5, code examples CC0.
