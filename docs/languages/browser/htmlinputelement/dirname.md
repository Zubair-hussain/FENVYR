# HTMLInputElement: dirName property

The **`dirName`** property of the `HTMLInputElement` interface is the directionality of the element and enables the submission of that value. It reflects the value of the `<input>` element's [`dirName`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/dirname) attribute. This property can be retrieved or set.

Valid only for [`hidden`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/hidden), [`text`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/text), [`search`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/search), [`url`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/url), [`tel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/tel), and [`email`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/email) `<input>` types, the `dirname` attribute controls how the element's directionality is submitted. When included, the form control will submit with two name/value pairs: the first being the [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#name) and [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value), and the second being the value of the [`dirname`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#dirname) attribute as the name, with a value of `ltr` or `rtl` as set by the browser.

## Value

A string. The direction of the element.

## Examples

```js
inputElement.dirName = "rtl";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/dirName. Licence: CC BY-SA 2.5, code examples CC0.
