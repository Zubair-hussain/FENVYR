# Using scroll snap events: Scroll snap events on Document and Window

In this article, we've covered the scroll snap events that fire on the `Element` interface, but the same events also fire on the `Document` and `Window` objects. See:

- `Document` `scrollsnapchange` and `scrollsnapchanging` event references.
- `Window` `scrollsnapchange` and `scrollsnapchanging` event references.

These work in much the same way as the `Element` versions, except that the overall HTML document has to be set as the scroll snap container (i.e., `scroll-snap-type` is set on the `<html>` element).

For example, if we took a similar example to the ones we've looked at above, where we've got a `<main>` element containing significant content:

```html
<main>
  <!-- Significant content -->
</main>
```

The `<main>` element could be turned into a scroll container using a combination of CSS properties, for example:

```css
main {
  width: 250px;
  height: 450px;
  overflow: scroll;
}
```

You could then implement scroll snapping behavior on the scrolling content by specifying the `scroll-snap-type` property on the `<html>` element:

```css
html {
  scroll-snap-type: block mandatory;
}
```

The following JavaScript snippet would cause the `scrollsnapchange` event to fire on the HTML document when a child of the `<main>` element becomes a newly-selected snap target. In the handler function, we set a `selected` class on the child referenced by the `SnapEvent.snapTargetBlock`, which could be used to style it to look like it has been selected (for example, with an animation) when the event fires.

```js
document.addEventListener("scrollsnapchange", (event) => {
  event.snapTargetBlock.classList.add("selected");
});
```

We could fire the event on `Window` instead, to achieve the same functionality:

```js
window.addEventListener("scrollsnapchange", (event) => {
  event.snapTargetBlock.classList.add("selected");
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Scroll_snap/Using_scroll_snap_events. Licence: CC BY-SA 2.5, code examples CC0.
