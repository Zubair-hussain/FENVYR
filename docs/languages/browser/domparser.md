# DOMParser

The **`DOMParser`** interface provides the ability to parse XML or HTML source code from a string into a DOM `Document`.

You can perform the opposite operation—converting a DOM tree into XML or HTML source—using the `XMLSerializer` interface.

In the case of an HTML document, you can also replace portions of the DOM with new DOM trees built from HTML by setting the value of the `Element.innerHTML` and `outerHTML` properties. These properties can also be read to fetch HTML fragments corresponding to the corresponding DOM subtree.

Note that `XMLHttpRequest` can parse XML and HTML directly from a URL-addressable resource, returning a `Document` in its `response` property.

> [!NOTE]
> Be aware that [block-level elements](https://developer.mozilla.org/en-US/docs/Glossary/Block-level_content) like `<p>` will be automatically closed if another block-level element is nested inside and therefore parsed before the closing `</p>` tag.

## Constructor

- `DOMParser()`
  - : Creates a new `DOMParser` object.

## Instance methods

- `DOMParser.parseFromString()`
  - : Parses an input `TrustedHTML` instance or string as HTML or XML and returns a `Document`.

## Examples

The documentation for `DOMParser.parseFromString()`, this interface's only method, contains examples for parsing XML, SVG, and HTML strings.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DOMParser. Licence: CC BY-SA 2.5, code examples CC0.
