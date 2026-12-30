# Document: characterSet property

The **`Document.characterSet`**
read-only property returns the [character encoding](https://developer.mozilla.org/en-US/docs/Glossary/Character_encoding) of the
document that it's currently rendered with.

> [!NOTE]
> A "character set" and a "character encoding" are related, but different. Despite the
> name of this property, it returns the _encoding_.

## Value

A string.

## Examples

```js
console.log(document.characterSet);
// document's character encoding, such as "ISO-8859-1" or "UTF-8"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/characterSet. Licence: CC BY-SA 2.5, code examples CC0.
