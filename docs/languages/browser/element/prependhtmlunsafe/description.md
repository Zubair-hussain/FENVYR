# Element: prependHTMLUnsafe() method: Description

The **`prependHTMLUnsafe()`** method is used to parse HTML input into a `DocumentFragment` and insert it into the element before the first child of the element. The method may optionally [sanitize](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) the input while parsing it.

For `<template>` elements, the HTML is inserted into the template contents (the template `DocumentFragment`), rather than as direct children.

The method uses context-aware HTML parsing, which may discard or rearrange elements depending on the parsing context (for example, a `<col>` element outside of a `<table>`).

Like all [_unsafe_ HTML setters](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#unsafe_methods), it will not remove additional items from its input, unless it is passed a sanitizer that removes them. However, it does not run scripts by default unless `runScripts: true` is provided as an option.

Unlike with `Element.innerHTML`, [declarative shadow roots](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom) in the input will be parsed into the DOM.
If the string of HTML defines more than one [declarative shadow root](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom) in a particular shadow host then only the first `ShadowRoot` is created — subsequent declarations are parsed as `<template>` elements within that shadow root.

### Security considerations

The suffix "Unsafe" in the method name indicates that it does not enforce removal of all XSS-unsafe HTML elements and attributes. This has extra security considerations as detailed in the sanitizer API ["Security considerations of the unsafe methods" section](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#security_considerations_of_the_unsafe_methods) and ["When should the unsafe methods be used?" section](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#when_should_the_unsafe_methods_be_used).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/prependHTMLUnsafe. Licence: CC BY-SA 2.5, code examples CC0.
