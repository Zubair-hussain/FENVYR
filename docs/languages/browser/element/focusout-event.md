# Element: focusout event

The **`focusout`** event fires when an element has lost focus, after the `blur` event. The two events differ in that `focusout` bubbles, while `blur` does not.

The opposite of `focusout` is the `focusin` event, which fires when the element has received focus.

The `focusout` event is not cancelable.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("focusout", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onfocusout = (event) => { }
```

## Event type

A `FocusEvent`. Inherits from `UIEvent` and `Event`.

## Examples

### Live example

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

form.addEventListener("focusin", (event) => {
  event.target.style.background = "pink";
});

form.addEventListener("focusout", (event) => {
  event.target.style.background = "";
});
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/focusout_event. Licence: CC BY-SA 2.5, code examples CC0.
