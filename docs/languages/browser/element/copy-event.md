# Element: copy event

The **`copy`** event of the [Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API) fires when the user initiates a copy action through the browser's user interface.

The event's default action is to copy the selection (if any) to the clipboard.

A handler for this event can _modify_ the clipboard contents by calling `setData(format, data)` on the event's `ClipboardEvent.clipboardData` property, and canceling the event's default action using `event.preventDefault()`.

However, the handler cannot _read_ the clipboard data.

It's possible to construct and dispatch a [synthetic](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#creating_and_dispatching_events) `copy` event, but this will not affect the system clipboard.

This event [bubbles](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Scripting/Event_bubbling) up the DOM tree, eventually to `Document` and `Window`, is [cancelable](https://developer.mozilla.org/en-US/docs/Web/API/Event/cancelable) and is [composed](https://developer.mozilla.org/en-US/docs/Web/API/Event/composed).

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("copy", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
oncopy = (event) => { }
```

## Event type

A `ClipboardEvent`. Inherits from `Event`.

## Examples

### Live example

#### HTML

```html
<div class="source" contenteditable="true">Copy text from this box.</div>
<div class="target" contenteditable="true">And paste it into this one.</div>
```

```css
div.source,
div.target {
  border: 1px solid gray;
  margin: 0.5rem;
  padding: 0.5rem;
  height: 1rem;
  background-color: #e9eef1;
}
```

#### JavaScript

```js
const source = document.querySelector("div.source");

source.addEventListener("copy", (event) => {
  const selection = document.getSelection();
  event.clipboardData.setData("text/plain", selection.toString().toUpperCase());
  event.preventDefault();
});
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/copy_event. Licence: CC BY-SA 2.5, code examples CC0.
