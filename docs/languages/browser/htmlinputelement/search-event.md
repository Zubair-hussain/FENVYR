# HTMLInputElement: search event

> This is not standard.

The **`search`** event is fired when a search is initiated using an `<input>` element of `type="search"`.

There are several ways a search can be initiated, such as by pressing <kbd>Enter</kbd> while the `<input>` is focused, or, if the [`incremental`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#incremental) attribute is present, after a UA-defined timeout elapses since the most recent keystroke (with new keystrokes resetting the timeout so the firing of the event is debounced).

Current UA implementations of `<input type="search">` have an additional control to clear the field. Using this control also fires the `search` event. In that case the `value` of the `<input>` element will be the empty string.

This event is not cancelable.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("search", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onsearch = (event) => { }
```

## Event type

A generic `Event`.

## Examples

```js
// addEventListener version
const input = document.querySelector('input[type="search"]');

input.addEventListener("search", () => {
  console.log(`The term searched for was ${input.value}`);
});
```

```js
// onsearch version (but note that this replaces other event listeners
// added using onsearch, if any)
const input = document.querySelector('input[type="search"]');

input.onsearch = () => {
  console.log(`The term searched for was ${input.value}`);
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/search_event. Licence: CC BY-SA 2.5, code examples CC0.
