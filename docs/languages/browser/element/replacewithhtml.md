# Element: replaceWithHTML() method

> This is experimental.

The **`replaceWithHTML()`** method of the `Element` interface is an [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML into a `DocumentFragment` using the [HTML Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) and insert it into the DOM as a replacement of the `Element`.

## Syntax

```js
replaceWithHTML(input)
replaceWithHTML(input, options)
```

### Parameters

- `input` (experimental)
  - : A string defining HTML to be sanitized and replace the element.
- `options` (optional) (experimental)
  - : An options object with the following optional parameters:
    - `sanitizer` (optional) (experimental)
      - : A `Sanitizer` or `SanitizerConfig` object which defines which items in the input will be removed, or the string `"default"` for the [default sanitizer configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API/Default_sanitizer_configuration).

        If this option is omitted, the default sanitizer configuration is used.
        Note that if you're using the same configuration multiple times, it's likely to be more efficient to use a `Sanitizer` than a `SanitizerConfig`.

### Return value

None (`undefined`).

### Exceptions

- `TypeError` (experimental)
  - : This is thrown if `options.sanitizer` is passed a:
    - `SanitizerConfig` that isn't [valid](https://developer.mozilla.org/en-US/docs/Web/API/SanitizerConfig#valid_configuration).
      For example, a configuration that includes both `elements` and `removeElements` configuration settings.
    - string that does not have the value `"default"`.
    - value that is not a `Sanitizer`, `SanitizerConfig`, or string.

- `HierarchyRequestError` `DOMException`
  - : Thrown when the parent node is a `Document`, an `<html>` element, a `<template>` element, or a hostless `DocumentFragment`. Note this differs from `Element.insertAdjacentHTML` which throws `NoModificationAllowedError` for a `Document` parent.

## Description

**`replaceWithHTML()`** is an [XSS-safe method](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods) to parse and sanitize a string of HTML into a `DocumentFragment` using the [HTML Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) and insert it into the DOM as a replacement of the `Element`.

Nothing happens if the node has no parent or the parent is a `<script>` element (and similar for SVG `<script>` elements).

It implements the same sanitization logic as all the other [XSS-safe HTML setters](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#safe_methods).

It should be used instead of `Element.replaceWithHTMLUnsafe()`, unless there is a specific need to allow unsafe elements and attributes.

## Examples

> [!NOTE]
> The [`setHTML()`](https://developer.mozilla.org/en-US/docs/Web/API/Element/setHTML#examples) page includes additional examples, including a live example, which are similar to how `replaceWithHTML()` can be used.

These examples show some of the ways you can use `replaceWithHTML()` to sanitize and inject a string of HTML.

### Basic usage with default sanitizer

Using the default sanitizer:

```js
const unsanitizedString = "<p><i>abc</i><script>alert(1)<" + "/script> def</p>";
const target = document.getElementById("target");

target.replaceWithHTML(unsanitizedString);
// Result is that the element is replaced with the following:
// <p><i>abc</i> def</p>
```

### Using a custom sanitizer

Using a custom `Sanitizer`, that allows only the `<div>`, `<p>`, `<button>`, and `<script>` elements. Note that `<script>` is XSS-unsafe, so it will be removed anyway:

```js
const unsanitizedString = "<p><i>abc</i><script>alert(1)<" + "/script> def</p>";
const target = document.getElementById("target");

const mySanitizer = new Sanitizer({
  elements: ["div", "p", "button", "script"],
});
target.replaceWithHTML(unsanitizedString, { sanitizer: mySanitizer });
// Result is that the element is replaced with the following:
// <p> def</p>
```

### Using a custom sanitizer with `removeElements`

Using a custom `SanitizerConfig`, that removes only the `<i>` element, as well as other XSS-unsafe elements and attributes that are always removed by this method.

```js
const unsanitizedString = "<p><i>abc</i><script>alert(1)<" + "/script> def</p>";
const target = document.getElementById("target");

target.replaceWithHTML(unsanitizedString, {
  sanitizer: { removeElements: ["i"] },
});
// Result is that the element is replaced with the following:
// <p> def</p>
// The <i> is removed by the custom setting, and the <script> is removed by default.
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/replaceWithHTML. Licence: CC BY-SA 2.5, code examples CC0.
