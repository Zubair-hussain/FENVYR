# `<style>` HTML style information element: Usage notes

The `<style>` element is typically included inside the `<head>` of the document. It can also be used in the [template contents](https://developer.mozilla.org/en-US/docs/Web/API/HTMLTemplateElement/content) of a `<template>` element, which can include any elements. In the `<body>`, it can be used as the first child of its parent element (see [Using `<style>` in the body](#using_style_in_the_body)).

If you include multiple `<style>` and `<link>` elements in your document, they will be applied to the DOM in the order they are included in the document — make sure you include them in the correct order, to avoid unexpected cascade issues.

In the same manner as `<link>` elements, `<style>` elements can include `media` attributes that contain [media queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries), allowing you to selectively apply internal stylesheets to your document depending on media features such as viewport width.

### Using `<style>` in the body

A `<style>` element can be used where flow content is expected, such as in the `<body>`, as long as it is the first child of its parent element and its stylesheet only styles that parent element and its descendants:

- Every style rule must be inside an `@scope` rule without a scope root selector, such as `@scope { ... }` or `@scope to (.x) { ... }`. Such an `@scope` rule is scoped to the `<style>` element's parent. It can itself be nested inside rules such as `@media`, `@supports`, `@container`, `@starting-style`, or `@layer`.
- An `@scope` rule with a scope root selector, such as `@scope (.card) { ... }`, must likewise be nested inside an `@scope` rule without a scope root selector.
- The stylesheet must not contain `@import` rules.

Browsers apply any `<style>` element in the body, but one that doesn't follow these rules is invalid HTML. The rules ensure that a `<style>` element in the body can't restyle content that the browser might already have rendered, other than its parent element.

At-rules such as `@font-face`, `@keyframes`, and `@property` define names for the whole document. To avoid restyling content that might already have been rendered, only use such names within the `<style>` element's parent, and pick names that aren't used elsewhere in the document.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/style. Licence: CC BY-SA 2.5, code examples CC0.
