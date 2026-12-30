# `containertimingignore` HTML global attribute

> This is experimental.

The **`containertimingignore`** [global attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes) is a boolean attribute that excludes an element and its descendants from contributing to the timing of any ancestor element marked with [`containertiming`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/containertiming).
For more details, see the `PerformanceContainerTiming` interface.

In the DOM, this attribute is reflected as `HTMLElement.containerTimingIgnore`.

## Examples

### Excluding a subtree from a container's timing

In this example, the `<div>` and its contents are excluded from the `"hero"` container's timing, while the image still contributes to it.

```html
<section containertiming="hero">
  <img src="hero.jpg" alt="" />
  <div containertimingignore>
    <!-- content painted here does not count toward the "hero" container's timing -->
  </div>
</section>
```

For examples of how to use the Container Timing API to get timing information, see `PerformanceContainerTiming`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Global_attributes/containertimingignore. Licence: CC BY-SA 2.5, code examples CC0.
