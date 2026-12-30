# HTMLInputElement: select() method

The **`select()`** method of the `HTMLInputElement` interface selects all the text in an `<input>` element that includes a text field.

Calling `element.select()` will not necessarily focus the input, so it is often used with `HTMLElement.focus()`.

## Syntax

```js
select()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

Click the button in this example to select all the text in the `<input>` element.

### HTML

```html
<input type="text" id="text-box" size="20" value="Hello world!" />
<button>Select text</button>
```

### JavaScript

```js
function selectText() {
  const input = document.getElementById("text-box");
  input.focus();
  input.select();
}

document.querySelector("button").addEventListener("click", selectText);
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/select. Licence: CC BY-SA 2.5, code examples CC0.
