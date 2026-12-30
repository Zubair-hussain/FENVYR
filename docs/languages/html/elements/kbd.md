# `<kbd>` HTML keyboard input element

The **`<kbd>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element represents user input (typically keyboard input). By default, the content text is displayed using the user agent's default monospace font.

`<kbd>` may be nested in various combinations with the `<samp>` (Sample Output) element to represent various forms of input or output based on visual cues.

```html
<p>
  Please press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> to re-render an
  MDN page.
</p>
```

```css
kbd {
  background-color: #eeeeee;
  border-radius: 3px;
  border: 1px solid #b4b4b4;
  box-shadow:
    0 1px 1px rgb(0 0 0 / 0.2),
    0 2px 0 0 rgb(255 255 255 / 0.7) inset;
  color: #333333;
  display: inline-block;
  font-size: 0.85em;
  font-weight: bold;
  line-height: 1;
  padding: 2px 4px;
  white-space: nowrap;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/kbd. Licence: CC BY-SA 2.5, code examples CC0.
