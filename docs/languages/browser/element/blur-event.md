# Element: blur event

The **`blur`** event fires when an element has lost focus. The event does not bubble, but the related `focusout` event that follows does bubble.

An element will lose focus if another element is selected.
An element will also lose focus if a style that does not allow focus is applied, such as `hidden`, or if the element is removed from the document — in both of these cases focus moves to the `body` element (viewport).
Note that browser behavior differs when a focused element is removed from the document. In Chromium-based browsers, removing a focused element triggers a `blur` event, while in Firefox it does not.

<!-- Prior to FF110 elements did not lose focus if the style changed to hidden (say) -->

The opposite of `blur` is the `focus` event, which fires when the element has _received_ focus.

The `blur` event is not cancelable.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("blur", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onblur = (event) => { }
```

## Event type

A `FocusEvent`. Inherits from `UIEvent` and `Event`.

## Examples

### Simple example

#### HTML

```html
<form id="form">
  <label>
    Some text:
    <input type="text" placeholder="text input" />
  </label>
  <label>
    Password:
    <input type="password" placeholder="password" />
  </label>
</form>
```

#### JavaScript

```js
const password = document.querySelector('input[type="password"]');

password.addEventListener("focus", (event) => {
  event.target.style.background = "pink";
});

password.addEventListener("blur", (event) => {
  event.target.style.background = "";
});
```

#### Result

### Event delegation

There are two ways of implementing event delegation for this event: by using the `focusout` event, or by setting the `useCapture` parameter of `addEventListener()` to `true`.

#### HTML

```html
<form id="form">
  <label>
    Some text:
    <input type="text" placeholder="text input" />
  </label>
  <label>
    Password:
    <input type="password" placeholder="password" />
  </label>
</form>
```

#### JavaScript

```js
const form = document.getElementById("form");

form.addEventListener(
  "focus",
  (event) => {
    event.target.style.background = "pink";
  },
  true,
);

form.addEventListener(
  "blur",
  (event) => {
    event.target.style.background = "";
  },
  true,
);
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/blur_event. Licence: CC BY-SA 2.5, code examples CC0.
