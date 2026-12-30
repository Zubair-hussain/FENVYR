# Window: scrollByLines() method

> This is not standard.

The **`Window.scrollByLines()`** method scrolls the document by
the specified number of lines.

## Syntax

```js
scrollByLines(lines)
```

### Parameters

- `lines`
  - : The number of lines to scroll the document by. It may be a
    positive or negative integer.

### Return value

None (`undefined`).

## Examples

```html
<button id="scroll-up">Up 5 lines</button>
<button id="scroll-down">Down 5 lines</button>
```

```js
document.getElementById("scroll-up").addEventListener("click", () => {
  window.scrollByLines(-5);
});
document.getElementById("scroll-down").addEventListener("click", () => {
  window.scrollByLines(5);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/scrollByLines. Licence: CC BY-SA 2.5, code examples CC0.
