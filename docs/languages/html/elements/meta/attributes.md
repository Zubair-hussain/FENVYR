# `<meta>` HTML metadata element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

> [!NOTE]
> The [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name) attribute has a specific meaning for the `<meta>` element.
> The [`itemprop`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/itemprop) attribute must not be set on a `<meta>` element that includes a [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name), [`http-equiv`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/http-equiv), or [`charset`](#charset) attribute.

- `charset`
  - : This attribute declares the document's character encoding. If the attribute is present, its value must be an ASCII case-insensitive match for the string `"utf-8"`, because UTF-8 is the only valid encoding for HTML5 documents. `<meta>` elements which declare a character encoding must be located entirely within the first 1024 bytes of the document.
- [`content`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/content)
  - : This attribute contains the value for the [`http-equiv`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/http-equiv) or [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name) attribute, depending on which is used.
- [`http-equiv`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/http-equiv)
  - : Defines a pragma directive, which are instructions for the browser for processing the document.
    The attribute's name is short for `http-equivalent` because the allowed values are names of equivalent HTTP headers.
- `media`
  - : The `media` attribute defines which media the theme color defined in the `content` attribute should be applied to.
    Its value is a [media query](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries/Using), which defaults to `all` if the attribute is missing.
    This attribute is only relevant when the element's [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name) attribute is set to [`theme-color`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name/theme-color).
    Otherwise, it has no effect, and should not be included.
- [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name)
  - : The `name` and `content` attributes can be used together to provide document metadata in terms of name-value pairs, with the `name` attribute giving the metadata name, and the `content` attribute giving the value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/meta. Licence: CC BY-SA 2.5, code examples CC0.
