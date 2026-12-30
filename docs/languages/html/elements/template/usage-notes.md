# `<template>` HTML content template element: Usage notes

This element has no permitted content, because everything nested inside it in the HTML source does not actually become the children of the `<template>` element. The `Node.childNodes` property of the `<template>` element is always empty, and you can only access said nested content via the special `content` property.

If you call `Node.appendChild()` or similar methods on the `<template>` element, then you would be inserting children into the `<template>` element itself, which is a violation of its content model and does not actually update the `DocumentFragment` returned by the `content` property. However if you use the [HTML Sanitizer API methods](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#sanitization_methods), then these will be correctly applied to the `content`.

Due to the way the `<template>` element is parsed, all `<html>`, `<head>`, and `<body>` opening and closing tags inside the template are syntax errors and are ignored by the parser, so `<template><head><title>Test</title></head></template>` is the same as `<template><title>Test</title></template>`.

There are three main ways to use the `<template>` element.

### Template document fragment

By default, the element's content is not rendered.
The corresponding `HTMLTemplateElement` interface includes a standard `content` property (without an equivalent content/markup attribute). This `content` property is read-only and holds a `DocumentFragment` that contains the DOM subtree represented by the template.

The `Node.cloneNode()` and `Document.importNode()` methods both create a copy of a node. The difference is that `importNode()` clones the node in the context of the calling document, whereas `cloneNode()` uses the document of the node being cloned. The document context determines the `CustomElementRegistry` for constructing any custom elements. For this reason, use `document.importNode()` to clone the `content` fragment so that custom element descendants are constructed using the definitions in the current document, rather than the separate document that owns the template content. See the `Node.cloneNode()` page's examples for more details.

Note that the `DocumentFragment` container itself should not have data attached to it. See the [Data on the DocumentFragment is not cloned](#data_on_the_documentfragment_is_not_cloned) example for more details.

### Declarative Shadow DOM

If the `<template>` element contains the [`shadowrootmode`](#shadowrootmode) attribute with a value of either `open` or `closed`, the HTML parser will immediately generate a shadow DOM. The element is replaced in the DOM by its content wrapped in a `ShadowRoot`, which is attached to the parent element.
This is the declarative equivalent of calling `Element.attachShadow()` to attach a shadow root to an element.

If the element has any other value for `shadowrootmode`, or does not have the `shadowrootmode` attribute, the parser generates a `HTMLTemplateElement`.
Similarly, if there are multiple declarative shadow roots, only the first one is replaced by a `ShadowRoot` — subsequent instances are parsed as `HTMLTemplateElement` objects.

Other attributes prefixed with `shadowroot` allow declarative customization of the `ShadowRoot`, such as controlling how slots are assigned.

### Out-of-order patching

> [!NOTE]
> This use case is still experimental and has limited browser support.
> See the [browser compatibility](#browser_compatibility) table for browser support information.

Traditionally, HTML is delivered in order and read, processed, and displayed from top to bottom. To change that order, you can either hide or rearrange elements with CSS or update the DOM produced by the HTML afterwards with JavaScript. However, many pages are composed of multiple parts that may be ready to render at different times, or that may be more important to deliver to the user earlier.

The `<template>` element allows for delivering HTML out-of-order, which involves replacing processing instruction markers with the contents of the `<template>` element (also referred to as **patching**).

For example, a `<?marker name="my-identifier">` processing instruction marker can be patched with the contents of a `<template for="my-identifier">` element supplied much later in the HTML. See the [Using `<template for>` for patching](#using_template_for_for_patching) example.

As well as the `<?marker>` processing instructions marker, a `<?start>` and `<?end>` pair can be used to contain temporary content (for example, `<?start name="my-identifier">Loading...<?end>`), which is temporarily shown until the `<template for="my-identifier">` is processed and the whole section is replaced. See the [Using `<template for>` for range patching](#using_template_for_for_range_patching) example.

When written in HTML, processing instructions can be provided with or without the trailing `?`, and the browser will add it if not supplied when parsing the DOM. Both `<?start?>` and `<?start>` are therefore valid and parsed as `<?start?>`. XML is stricter and requires the trailing `?`.

If the `for` attribute does not match any marker processing instruction `name`, the `<template>` content will remain hidden in the DOM and won't be used in any patch.

To prevent components from updating unrelated parts of the DOM, `<template for="...">` elements can only patch markers inside the `<template>` parent's DOM tree. The only exception is `<template>` elements that are direct children of the `<body>` element — they can also patch `<head>` elements to allow updating `<title>` and other `<head>` elements.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/template. Licence: CC BY-SA 2.5, code examples CC0.
