# HTMLElement: containerTimingIgnore property

> This is experimental.

The **`containerTimingIgnore`** property of the `HTMLElement` interface excludes the element and its descendants from contributing to the timing of any ancestor container root in the [Container Timing API](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceContainerTiming).

The `containerTimingIgnore` property reflects the value of the [`containertimingignore`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/containertimingignore) attribute.

## Value

A boolean value.

## Examples

### Logging the value of `containerTimingIgnore`

In this example, adding the [`containertimingignore`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/containertimingignore) attribute to a `<div>` element excludes it from its ancestor container's timing.

```html
<section containertiming="hero">
  <div containertimingignore id="ignored">
    <!-- ... -->
  </div>
</section>
```

We can then read the property and log its value:

```js
const el = document.getElementById("ignored");
console.log(el.containerTimingIgnore); // true
```

For examples of how to use the Container Timing API to get timing information, see `PerformanceContainerTiming`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/containerTimingIgnore. Licence: CC BY-SA 2.5, code examples CC0.
