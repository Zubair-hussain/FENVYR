# HTMLElement: style property: Value

A live `CSSStyleProperties` object.

> [!NOTE]
> Earlier versions of the specification returned a `CSSStyleDeclaration` (from which `CSSStyleProperties` is derived).
> See the [browser compatibility](#browser_compatibility) table for browser support information.

Although the `style` property itself is read-only in the sense that you can't replace the `CSSStyleProperties` object, you can still assign to the `style` property directly, which is equivalent to assigning to its `cssText` property. You can also modify the `CSSStyleProperties` object using the `setProperty()` and `removeProperty()` methods.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/style. Licence: CC BY-SA 2.5, code examples CC0.
