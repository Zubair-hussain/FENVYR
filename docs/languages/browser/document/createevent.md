# Document: createEvent() method

> [!WARNING]
> Many methods used with `createEvent`, such as `initCustomEvent`, are deprecated.
> Use [event constructors](https://developer.mozilla.org/en-US/docs/Web/API/CustomEvent) instead.

Creates an [event](https://developer.mozilla.org/en-US/docs/Web/API/Event) of the type specified. The
returned object should be first initialized and can then be passed to
`EventTarget.dispatchEvent`.

## Syntax

```js
createEvent(type)
```

### Parameters

- `type`
  - : A string that represents the type of event to be created. Possible event types include `"UIEvents"`, `"MouseEvents"`, `"MutationEvents"`, and `"HTMLEvents"`. See [Notes](#notes) section for details.

### Return value

An [Event](https://developer.mozilla.org/en-US/docs/Web/API/Event) object.

## Examples

```js
// Create the event.
const event = document.createEvent("Event");

// Define that the event name is 'build'.
event.initEvent("build", true, true);

// Listen for the event.
elem.addEventListener("build", (e) => {
  // e.target matches elem
});

// Target can be any Element or other EventTarget.
elem.dispatchEvent(event);
```

## Notes

Event type strings suitable for passing to `createEvent()` are listed in the
[DOM standard — see the table in step 2](https://dom.spec.whatwg.org/#dom-document-createevent). Bear in mind that most event objects now have constructors, which
are the modern recommended way to create event object instances.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/createEvent. Licence: CC BY-SA 2.5, code examples CC0.
