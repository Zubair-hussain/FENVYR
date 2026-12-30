# HTMLElement: hidePopover() method

The **`hidePopover()`** method of the `HTMLElement` interface hides a [popover](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) element (i.e., one that has a valid [`popover`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) attribute) by removing it from the top layer and styling it with `display: none`.

When `hidePopover()` is called on a showing element with the [`popover`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) attribute, a `beforetoggle` event will be fired, followed by the popover being hidden, and then the `toggle` event firing.

## Syntax

```js
hidePopover()
```

### Parameters

None.

### Return value

None (`undefined`).

### Exceptions

- `InvalidStateError` `DOMException`
  - : Thrown if this method is called while another popover is already in the process of being shown or hidden (e.g., within a `beforetoggle` event listener).

## Examples

### Hiding a popover

The following example provides functionality to hide a popover by pressing a particular key on the keyboard.

#### HTML

```html
<button popovertarget="mypopover">Toggle popover's display</button>
<div id="mypopover" popover="manual">
  You can press <kbd>h</kbd> on your keyboard to close the popover.
</div>
```

#### JavaScript

```js
const popover = document.getElementById("mypopover");

document.addEventListener("keydown", (event) => {
  if (event.key === "h") {
    popover.hidePopover();
  }
});
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/hidePopover. Licence: CC BY-SA 2.5, code examples CC0.
