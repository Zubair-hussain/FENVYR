# Element: elementTiming property

> This is experimental.

The **`elementTiming`** property of the `Element` interface identifies elements for observation in the `PerformanceElementTiming` API.

The `elementTiming` property reflects the value of the [`elementtiming`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/elementtiming) attribute.

## Value

A string.

## Examples

### Logging the value of `elementTiming`

In this example, adding the [`elementtiming`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/elementtiming) attribute to the `<img>` element sets the image to be observed.

```html
<img
  src="image.jpg"
  alt="a nice image"
  elementtiming="big-image"
  id="myImage" />
```

You can get the string value of the `elementtiming` HTML attribute by calling `el.elementTiming`.

```js
const el = document.getElementById("myImage");
console.log(el.elementTiming); // "big-image"
```

For a more complete example on how to use the Element Timing API, see `PerformanceElementTiming`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/elementTiming. Licence: CC BY-SA 2.5, code examples CC0.
