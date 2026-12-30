# `<xmp>` HTML plain text rendering element

## Summary

The **`<xmp>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element renders text between the start and end tags without interpreting the HTML in between and using a monospaced font. The HTML2 specification recommended that it should be rendered wide enough to allow 80 characters per line.

> [!NOTE]
> Do not use this element.
>
> - It has been deprecated since HTML3.2 and was not implemented in a consistent way. It was completely removed from current HTML.
> - Use the `<pre>` element or, if semantically adequate, the `<code>` element instead. Note that you will need to escape the `<` character as `&lt;` and the `&` character as `&amp;` to make sure they are not interpreted as markup.
> - A monospaced font can also be obtained on any element, by applying an adequate [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) style using `monospace` as the generic-font value for the `font-family` property.

## Attributes

This element has no other attributes than the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes), common to all elements.

## DOM interface

This element implements the `HTMLElement` interface.

<!-- ## Technical summary -->

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/xmp. Licence: CC BY-SA 2.5, code examples CC0.
