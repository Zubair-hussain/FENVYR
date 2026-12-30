# HTMLInputElement: labels property

The **`HTMLInputElement.labels`** read-only property returns a `NodeList` of the `<label>` elements associated with the `<input>` element.
If the element has the type `hidden`, the property returns `null`.

## Value

A `NodeList`, or `null` if the element's type is `hidden`.

## Examples

### HTML

```html
<label id="label1" for="test">Label 1</label>
<input id="test" />
<label id="label2" for="test">Label 2</label>
```

### JavaScript

```js
const input = document.getElementById("test");
for (const label of input.labels) {
  console.log(label.textContent); // "Label 1" and "Label 2"
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/labels. Licence: CC BY-SA 2.5, code examples CC0.
