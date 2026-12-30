# Blob: size property

The **`size`** read-only property of the `Blob` interface returns
the size of the `Blob` or `File` in bytes.

## Value

The number of bytes of data contained within the `Blob` (or
`Blob`-based object, such as a `File`).

## Examples

This example uses an `<input>` element of type `file` to ask
the user for a group of files, then iterates over those files outputting their names and
lengths in bytes.

### HTML

```html
<input type="file" id="input" multiple />
<output id="output">Choose files…</output>
```

```css
output {
  display: block;
  margin-top: 16px;
}
```

### JavaScript

```js
const input = document.getElementById("input");
const output = document.getElementById("output");

input.addEventListener("change", (event) => {
  output.innerText = "";

  for (const file of event.target.files) {
    output.innerText += `${file.name} has a size of ${file.size} bytes.\n`;
  }
});
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Blob/size. Licence: CC BY-SA 2.5, code examples CC0.
