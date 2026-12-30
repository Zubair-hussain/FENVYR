# Notification: click event

The **`click`** event of the `Notification`
interface fires when the user clicks on displayed `Notification`.

The default behavior is to move the focus to the viewport of the notification's related
[browsing context](https://html.spec.whatwg.org/multipage/browsers.html#browsing-context).
If you don't want that behavior, call `preventDefault()` on the event object.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("click", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onclick = (event) => { }
```

## Event type

A generic `Event`.

## Examples

In the following example, we use an onclick handler to open a webpage in a new tab
(specified by the inclusion of the `'_blank'` parameter) once a notification
is clicked:

```js
notification.onclick = (event) => {
  event.preventDefault(); // prevent the browser from focusing the Notification's tab
  window.open("https://www.mozilla.org", "_blank");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/click_event. Licence: CC BY-SA 2.5, code examples CC0.
