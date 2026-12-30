# `containertiming` HTML global attribute

> This is experimental.

The **`containertiming`** [global attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes) marks an element as a _container root_, for which `PerformanceContainerTiming` entries can be observed by `PerformanceObserver` objects using the `"container"` type.

Any paints to new areas inside the container root's subtree contribute to the container's timing (content painted inside the container root itself is excluded, as are repaints to already painted areas).
Timing entries are reported only until the user scrolls or interacts with the page.
Descendant subtrees can be excluded from a container's timing using the [`containertimingignore`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/containertimingignore) attribute.
For more details, see the `PerformanceContainerTiming` interface.

In the DOM, this attribute is reflected as `HTMLElement.containerTiming`.

## Value

A string that identifies the container.
This is returned in `PerformanceContainerTiming.identifier`.

## Examples

### Marking a container root

This example marks two elements as container roots, identified as `"hero"` and `"product-list"`.

```html
<section containertiming="hero">
  <h1>Welcome</h1>
  <img src="hero.jpg" alt="" />
</section>

<div containertiming="product-list">
  <!-- product cards -->
</div>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Global_attributes/containertiming. Licence: CC BY-SA 2.5, code examples CC0.
