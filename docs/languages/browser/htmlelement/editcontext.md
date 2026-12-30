# HTMLElement: editContext property

> This is experimental.

The **`editContext`** property of the `HTMLElement` interface gets and sets an element's associated `EditContext` object.

The `EditContext API` can be used to build rich text editors on the web that support advanced text input experiences, such as Input Method Editor (IME) composition, emoji picker, or any other platform-specific editing-related UI surfaces.

## Value

An `EditContext` object or `null`.

### Possible elements

Setting the `editContext` property only works on certain types of elements:

- One of these HTML elements: [`<article>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/article), [`<aside>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/aside), [`<blockquote>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/blockquote), [`<body>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/body), [`<div>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/div), [`<footer>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/footer), [`<h1>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/Heading_Elements), [`<h2>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/Heading_Elements), [`<h3>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/Heading_Elements), [`<h4>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/Heading_Elements), [`<h5>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/Heading_Elements), [`<h6>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/Heading_Elements), [`<header>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/header), [`<main>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/main), [`<nav>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/nav), [`<p>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/p), [`<section>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/section), or [`<span>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/span).
- A valid [custom element](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements).
- A [`<canvas>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/canvas) element.

If you try to set the `editContext` property on an element that is not one of the above, a `NotSupportedError` `DOMException` is thrown.

### Element association

Setting the `editContext` property of an element to an `EditContext` instance associates that element with the `EditContext` instance.

The association is one-to-one:

- An element can only be associated to one `EditContext` instance.
- An `EditContext` instance can only be associated to one element.

If you try to associate an already associated `EditContext` instance to a different element, a `DOMException` is thrown.

If you try to associate an other `EditContext` instance to an element that's already associated, a `DOMException` is also thrown.

To check whether an element is associated with an `EditContext` instance already, use the `EditContext.attachedElements()` method.

### Garbage collection

An `EditContext` instance will keep its associated element alive if it has other live references, even if the associated element is removed from the DOM.

If you want to make sure the element is garbage collected, clear the `editContext` property of the element.

## Examples

### Setting an element's `editContext` property

This example shows how to set the `editContext` property of a `<canvas>` element to a new `EditContext` instance in order to make the element editable.

```html
<canvas id="editor-canvas"></canvas>
```

```js
const canvas = document.getElementById("editor-canvas");
const editContext = new EditContext();
canvas.editContext = editContext;
```

### Clearing an element's `editContext` property

This example shows how to clear the `editContext` property of an editable `<canvas>` element in order to safely remove the element from the DOM.

```html
<canvas id="editor-canvas"></canvas>
```

```js
// Create the EditContext and associate it with the canvas element.
const canvas = document.getElementById("editor-canvas");
const editContext = new EditContext();
canvas.editContext = editContext;

// Later, clear the editContext property, and remove the element.
canvas.editContext = null;
canvas.remove();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/editContext. Licence: CC BY-SA 2.5, code examples CC0.
