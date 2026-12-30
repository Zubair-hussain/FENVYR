# EditContext API: Examples

### Basic usage

To use the EditContext API, you need to create an instance of the `EditContext` interface, and then attach it to the DOM element you want to make editable by using the `editContext` property. The DOM element can be any element, including a `<div>` or a `<canvas>` element.

```html
<canvas id="editor-canvas"></canvas>
```

```js
const canvas = document.getElementById("editor-canvas");
const editContext = new EditContext();
canvas.editContext = editContext;
```

An `EditContext` instance can only be attached to one DOM element at a time.

Attaching an `EditContext` instance to a DOM element makes the element focusable, as part of the document's focus order. The user can enter text into the element using the input method of their choice, and you can use event fired by the `EditContext` instance to render the text and selection.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/EditContext_API. Licence: CC BY-SA 2.5, code examples CC0.
