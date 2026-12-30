# `<details>` HTML details disclosure element: Usage notes

A `<details>` widget can be in one of two states. The default _closed_ state displays only the triangle and the label inside `<summary>` (or a user agent-defined default string if no `<summary>`).

When the user clicks on the widget or focuses it then presses the space bar, it "twists" open, revealing its contents. The common use of a triangle which rotates or twists around to represent opening or closing the widget is why these are sometimes called "twisty".

You can programmatically open and close the widget by setting/removing its [`open`](#open) attribute.

### Styling the `<details>` element

The `<details>` element can be thought of as a container of two elements: the `<summary>` element, which is visible both when expanded and collapsed; and the `::details-content` pseudo-element, whose contents are hidden when collapsed.

The `<summary>` element is automatically given a `display` value of `list-item`. You can style the marker just like a list marker, using `list-style-type`, `list-style-position`, `::marker`, etc. See also [Changing the summary's icon](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/summary#changing_the_summarys_icon).

The `::details-content` pseudo-element enables you to animate the transition between open and closed. See the [`::details-content` reference page](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/::details-content#transition_example) for an example.

### Events

In addition to the usual events supported by HTML elements, the `<details>` element supports the `toggle` event, which is dispatched to the `<details>` element whenever its state changes between open and closed. It is sent _after_ the state is changed, although if the state changes multiple times before the browser can dispatch the event, the events are coalesced so that only one is sent.

You can use an event listener for the `toggle` event to detect when the widget changes state:

```js
details.addEventListener("toggle", (event) => {
  if (details.open) {
    /* the element was toggled open */
  } else {
    /* the element was toggled closed */
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/details. Licence: CC BY-SA 2.5, code examples CC0.
