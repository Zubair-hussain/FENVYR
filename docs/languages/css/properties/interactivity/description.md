# `interactivity` CSS property: Description

The `interactivity` property can be used to set whether an element and its descendants are inert. See the HTML [`inert`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/inert) attribute reference page for a detailed description of the inert state.

A typical use case for `interactivity: inert` is in paginated content, like carousels, when you only want the currently-visible page's content and controls to be interacted with. In such cases, unexpectedly focusing on an off-screen link or button could spoil the experience.

If an element's inert state is specified both by HTML (the `inert` attribute, or an automatic browser setting) and CSS (the `interactive` property) at the same time, the CSS will have no effect — it cannot override the HTML's inertness.

For example, the following HTML element will be inert:

```html
<button inert>You can't press me</button>
```

Setting `interactive: auto` on it will have no effect.

### Default inertness

Most elements are interactive by default, but this is not always the case:

- An element's ancestor may be set to an inert state, via the `interactive` property or the `inert` attribute.
- While a modal `<dialog>` is displayed, the rest of the page is set to an inert state automatically.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/interactivity. Licence: CC BY-SA 2.5, code examples CC0.
