# File: webkitRelativePath property

The **`webkitRelativePath`** read-only property of the `File` interface
contains a string which specifies the file's path relative to the
directory selected by the user in an `<input>` element with its
[`webkitdirectory`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#webkitdirectory) attribute set.

## Value

A string containing the path of the file relative to the ancestor
directory the user selected.

## Example

In this example, a directory picker is presented which lets the user choose one or more
directories. When the `change` event occurs, a list of all files contained
within the selected directory hierarchies is generated and displayed.

### HTML

```html
<input type="file" id="file-picker" name="fileList" webkitdirectory multiple />
<output id="output"></output>
```

```css
output {
  display: block;
  white-space: pre-wrap;
}
```

### JavaScript

```js
const output = document.getElementById("output");
const filePicker = document.getElementById("file-picker");

filePicker.addEventListener("change", (event) => {
  const files = event.target.files;

  for (const file of files) {
    output.textContent += `${file.webkitRelativePath}\n`;
  }
});
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/File/webkitRelativePath. Licence: CC BY-SA 2.5, code examples CC0.
