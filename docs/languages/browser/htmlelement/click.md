# HTMLElement: click() method

The **`HTMLElement.click()`** method simulates a mouse click on an element. When called on an element, the element's `click` event is fired (unless its [`disabled`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/disabled) attribute is set).

## Syntax

```js
click()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

Simulate a mouse-click when moving the mouse pointer over a checkbox:

### HTML

```html
<form>
  <input type="checkbox" id="myCheck" />
</form>
```

### JavaScript

```js
const checkbox = document.getElementById("myCheck");

// On mouse-over, execute myFunction
checkbox.addEventListener("mouseover", () => {
  // Simulate a mouse click
  checkbox.click();
});

checkbox.addEventListener("click", () => {
  console.log("click event occurred");
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/click. Licence: CC BY-SA 2.5, code examples CC0.
