# Element: attachShadow() method: Description

The **`Element.attachShadow()`** method attaches a shadow DOM tree to the specified element and returns a reference to its `ShadowRoot`.

This is the programmatic mechanism to create a `ShadowRoot`, which is the root node of a [Shadow DOM](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_shadow_DOM) attached to a host element (it is also possible to create a `ShadowRoot` declaratively using the [`shadowrootmode`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#shadowrootmode) attribute of the `<template>` element).
It is used for creating [custom elements](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements).

### Elements you can attach a shadow to

Note that you can't attach a shadow root to every type of element.
There are some that can't have a shadow DOM for security reasons (for example `<a>`).

The following is a list of elements you _can_ attach a shadow root to:

- Any autonomous custom element with a [valid name](https://html.spec.whatwg.org/multipage/custom-elements.html#valid-custom-element-name)
- `<article>`
- `<aside>`
- `<blockquote>`
- `<body>`
- `<div>`
- `<footer>`
- `<h1>`
- `<h2>`
- `<h3>`
- `<h4>`
- `<h5>`
- `<h6>`
- `<header>`
- `<main>`
- `<nav>`
- `<p>`
- `<section>`
- `<span>`

### Calling this method on an element that is already a shadow host

The method may be called on an element that already has a [declarative shadow root](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom), provided the specified mode `mode` matches the existing mode.
In this case the `ShadowRoot` that was already present will be cleared and returned.
This allows for cases where, for example, server-side rendering has already declaratively created a shadow root, and then client-side code attempts to attach the root again.

Otherwise calling `attachShadow()` on an element that already has a shadow root will throw an exception.

### Open and closed shadow roots

A shadow root can be attached with an encapsulation [mode](#mode), which is specified as either `open` or `closed`.

If the `{mode: "open"}` argument is passed, the host element's `shadowRoot` property can subsequently be used to get the attached shadow root.
This can be used to access elements in the Shadow DOM:

```js
element.attachShadow({ mode: "open" });
element.shadowRoot; // Returns a ShadowRoot obj
```

If `{mode: "closed"}` is passed then the Element's `shadowRoot` property is set to `null`.
Note that JavaScript can still access a closed shadow root by storing the value returned by the function.

```js
element.attachShadow({ mode: "closed" });
element.shadowRoot; // Returns null
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/attachShadow. Licence: CC BY-SA 2.5, code examples CC0.
