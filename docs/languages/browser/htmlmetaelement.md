# HTMLMetaElement

The **`HTMLMetaElement`** interface contains descriptive metadata about a document provided in HTML as [`<meta>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta) elements.
This interface inherits all of the properties and methods described in the `HTMLElement` interface.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLMetaElement.content`
  - : The 'value' part of the name-value pairs of the document metadata.
- `HTMLMetaElement.httpEquiv`
  - : The name of the pragma directive, the HTTP response header, for a document.
- `HTMLMetaElement.media`
  - : The media context for a `theme-color` metadata property.
- `HTMLMetaElement.name`
  - : The 'name' part of the name-value pairs defining the named metadata of a document.
- `HTMLMetaElement.scheme` (deprecated)
  - : Defines the scheme of the value in the `HTMLMetaElement.content` attribute.
    This is deprecated and should not be used on new web pages.

## Instance methods

_No specific method; inherits methods from its parent, `HTMLElement`._

## Examples

The following two examples show a general approach to using the `HTMLMetaElement` interface.
For specific examples, see the pages for the individual properties as described in the [Instance properties](#instance_properties) section above.

### Setting the page description metadata

The following example creates a new `<meta>` element with a `name` attribute set to [`description`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name#meta_names_defined_in_the_html_specification).
The `content` attribute sets a description of the document and is appended to the document `<head>`:

```js
const meta = document.createElement("meta");
meta.name = "description";
meta.content =
  "The <meta> element can be used to provide document metadata in terms of name-value pairs, with the name attribute giving the metadata name, and the content attribute giving the value.";
document.head.appendChild(meta);
```

### Setting the viewport metadata

The following example shows how to create a new `<meta>` element with a `name` attribute set to [`viewport`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name/viewport).
The `content` attribute sets the viewport size and is appended to the document `<head>`:

```js
const meta = document.createElement("meta");
meta.name = "viewport";
meta.content = "width=device-width";
document.head.appendChild(meta);
```

For more information on setting the viewport, see [`<meta name="viewport">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name/viewport).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLMetaElement. Licence: CC BY-SA 2.5, code examples CC0.
