# Content categories: Palpable content

**Palpable content** is content that is neither empty nor hidden; it is content that is rendered and substantive. Palpable content is not used to define content models but is used to define a general rule: Elements whose content model allows any flow content or phrasing content should have at least one node in its contents that is palpable content and that does not have the `hidden` attribute specified.

The palpable elements are:

- `<a>`
- `<abbr>`
- `<address>`
- `<article>`
- `<aside>`
- `<b>`
- `<bdi>`
- `<bdo>`
- `<blockquote>`
- `<button>`
- `<canvas>`
- `<cite>`
- `<code>`
- `<data>`
- `<del>`
- `<details>`
- `<dfn>`
- `<div>`
- `<em>`
- `<embed>`
- `<fieldset>`
- `<footer>`
- `<figure>`
- `<form>`
- `<iframe>`
- `<img>`
- `<ins>`
- `<kbd>`
- `<label>`
- `<main>`
- `<map>`
- `<mark>`
- `<math>`
- `<meter>`
- `<nav>`
- `<object>`
- `<p>`
- `<picture>`
- `<pre>`
- `<progress>`
- `<q>`
- `<ruby>`
- `<s>`
- `<samp>`
- `<search>`
- `<section>`
- `<select>`
- `<small>`
- `<span>`
- `<strong>`
- `<sub>`
- `<sup>`
- `<svg>`
- `<table>`
- `<textarea>`
- `<time>`
- `<u>`
- `<var>`
- `<video>`
- [Autonomous custom elements](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements)
- Plain text that is not inter-element [whitespace](https://developer.mozilla.org/en-US/docs/Glossary/Whitespace)

Some elements belong to this category only under specific conditions:

- `<audio>`, if the [`controls`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/audio#controls) attribute is present
- `<dl>`, if the element's children include at least one name-value group
- `<input>`, if the [type](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#type) attribute is not in the hidden state
- `<ol>`, if its children include at least one `<li>` element
- `<ul>`, if its children include at least one `<li>` element

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Content_categories. Licence: CC BY-SA 2.5, code examples CC0.
