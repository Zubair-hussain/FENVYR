# `:active-view-transition-type()` CSS pseudo-class: Description

[View transition types](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using_types) provide a mechanism by which different **types** can be specified for active view transitions. Types can be set on view transitions in multiple ways:

- For same-document (SPA) view transitions, specify types in the [`types`](https://developer.mozilla.org/en-US/docs/Web/API/Document/startViewTransition#types) option of the `startViewTransition()` method.
- For cross-document view transitions, specify types in the [`types`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@view-transition#types) descriptor of the `@view-transition` at-rule.
- You can also modify the active view transition's types on-the-fly via the `types` property of the corresponding `ViewTransition` object:
  - For same-document view transitions, this is the `ViewTransition` object returned by the `startViewTransition()` method.
  - For cross-document view transitions, the `ViewTransition` object is available in the `viewTransition` property of the `pageswap` event object in the case of the outgoing page, and the `viewTransition` property of the `pagereveal` event object in the case of the incoming page.
  - You can also access the active `ViewTransition` via the `Document.activeViewTransition` property. This provides a consistent way to access the active view transition in any context.

Once the active view transition has one or more types set on it, the `:active-view-transition-type()` pseudo-class can be applied to the document root element to set custom styles for each type. The pseudo-class takes a comma-separated list of types as its argument to specify the types that can be set on the active view transition for the selector to be matched.

For example, you might want to apply different transition animations to an `<img>` element in an image gallery app as the displayed image changes, depending on whether you are moving forward or backward in the sequence, deleting an image, or adding an image into the sequence.

### OR versus AND behavior

It is important to note that the comma-separated list of types specified inside the `:active-view-transition-type()` pseudo-class provides OR behavior — if one or more of these types are set on the active view transition, the selector will match.

For example, in this case, the selector will match if the active view transition has a type of `forwards`, `backwards`, or both:

```css
html:active-view-transition-type(forwards, backwards) {
  /* ... */
}
```

If you want to specify AND behavior — that is, all the types must be set for the selector to match — you can do so by chaining multiple `:active-view-transition-type()` pseudo-classes together. In the following case, the selector will only match if the active view transition has types of `slide` _and_ `forwards`:

```css
html:active-view-transition-type(slide):active-view-transition-type(forwards) {
  /* ... */
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:active-view-transition-type. Licence: CC BY-SA 2.5, code examples CC0.
