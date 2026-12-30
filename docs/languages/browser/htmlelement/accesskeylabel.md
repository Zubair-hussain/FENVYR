# HTMLElement: accessKeyLabel property

The **`HTMLElement.accessKeyLabel`**
read-only property returns a string containing the element's
browser-assigned access key (if any); otherwise it returns an empty string.

## Example

### HTML

```html
<button accesskey="h" title="Caption" id="btn1">Hover me</button>
```

### JavaScript

```js
const btn = document.getElementById("btn1");
const shortcutLabel = btn.accessKeyLabel || btn.accessKey;
btn.title += ` [${shortcutLabel.toUpperCase()}]`;

btn.onclick = () => {
  const feedback = document.createElement("output");
  feedback.textContent = "Pressed!";
  btn.insertAdjacentElement("afterend", feedback);
};
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/accessKeyLabel. Licence: CC BY-SA 2.5, code examples CC0.
