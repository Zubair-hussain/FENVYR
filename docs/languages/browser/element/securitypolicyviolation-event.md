# Element: securitypolicyviolation event

The **`securitypolicyviolation`** event is fired when a [Content Security Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) is violated.

The event is fired on the element when there is a violation of the CSP policy.

This event [bubbles](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Scripting/Event_bubbling) to the `Window` object, and is [composed](https://developer.mozilla.org/en-US/docs/Web/API/Event/composed).

> [!NOTE]
> You should generally add the handler for this event to a top-level object (i.e., `Window` or `Document`).
> While HTML elements can technically be the target of the `securitypolicyviolation` event, in reality this event does not fire on them—for example, a blocked `<img>` source directly triggers this event on `document` as the target, instead of bubbling from the `<img>` element.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("securitypolicyviolation", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onsecuritypolicyviolation = (event) => { }
```

## Event type

A `SecurityPolicyViolationEvent`. Inherits from `Event`.

## Examples

### Listening for securitypolicyviolation on Window

The code below shows how you might add an event handler function using the `onsecuritypolicyviolation` global event handler property (but note that this replaces other event listeners added using `onsecuritypolicyviolation`, if any) or `addEventListener()` on the top level `Window` (you could use exactly the same approach on `Document`).

```js
window.onsecuritypolicyviolation = (e) => {
  // Handle SecurityPolicyViolationEvent e here
};

window.addEventListener("securitypolicyviolation", (e) => {
  // Handle SecurityPolicyViolationEvent e here
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/securitypolicyviolation_event. Licence: CC BY-SA 2.5, code examples CC0.
