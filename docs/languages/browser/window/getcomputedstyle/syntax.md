# Window: getComputedStyle() method: Syntax

```js
getComputedStyle(element)
getComputedStyle(element, pseudoElt)
```

### Parameters

- `element`
  - : The `Element` for which to get the computed style.
- `pseudoElt` (optional)
  - : A string specifying the pseudo-element to match.
    Omitted (or `null`) for real elements.

### Return value

A _live_ `CSSStyleProperties` object, which updates automatically when the element's styles change.

> [!NOTE]
> Earlier versions of the specification returned a `CSSStyleDeclaration` (from which `CSSStyleProperties` is derived).
> See the [browser compatibility](#browser_compatibility) table for browser support information.

> [!WARNING]
> Returned values are sometimes deliberately inaccurate.
> To avoid the "CSS History Leak" security issue, browsers may lie about the computed styles for a visited link, returning values as if the user never visited the linked URL.
> See [Plugging the CSS history leak](https://blog.mozilla.org/security/2010/03/31/plugging-the-css-history-leak/) and [Privacy-related changes coming to CSS `:visited`](https://hacks.mozilla.org/2010/03/privacy-related-changes-coming-to-css-vistited/) for examples of how this is implemented.

### Exceptions

- `TypeError`
  - : If the passed object is not an `Element` or the `pseudoElt` is not a valid pseudo-element selector or is `::part()` or `::slotted()`.

    > [!NOTE]
    > Valid pseudo-element selector refers to syntactic validity, e.g., `::unsupported` is considered valid, even though the pseudo-element itself is not supported.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/getComputedStyle. Licence: CC BY-SA 2.5, code examples CC0.
