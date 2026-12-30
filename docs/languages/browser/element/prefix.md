# Element: prefix property

The **`Element.prefix`** read-only property returns the
namespace prefix of the specified element, or `null` if no prefix is
specified.

## Value

A string or `null`.

## Examples

The following logs "x" to the console.

```xml
<x:div onclick="console.log(this.prefix)"/>
```

## Notes

This will only work when a namespace-aware parser is used, i.e., when a document is
served with an XML MIME type. This will not work for HTML documents.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/prefix. Licence: CC BY-SA 2.5, code examples CC0.
