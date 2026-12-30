# HTMLElement: draggable property

The **`draggable`** property of the `HTMLElement` interface gets and sets a `Boolean` primitive indicating if the element is draggable.

It reflects the value of the [`draggable`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/draggable) HTML global attribute.

## Value

A `Boolean` primitive that is `true` if the element is draggable, `false` otherwise.

## Examples

The following example shows how to enable or disable the element's ability to drag via script:

```js
const draggableElement = document.querySelector(".draggable-element");
const notDraggableElement = document.querySelector(".not-draggable-element");

// enable the target element's ability to drag
draggableElement.draggable = true;

// disable the target element's ability to drag
notDraggableElement.draggable = false;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/draggable. Licence: CC BY-SA 2.5, code examples CC0.
