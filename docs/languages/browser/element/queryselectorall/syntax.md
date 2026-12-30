# Element: querySelectorAll() method: Syntax

```js
querySelectorAll(selectors)
```

### Parameters

- `selectors`
  - : A string containing one or more selectors to match. This string
    must be a valid CSS selector string; if it isn't, a `SyntaxError` exception
    is thrown.

    Note that the HTML specification does not require attribute values to be valid CSS identifiers. If a [`class`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/class) or [`id`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/id) attribute value is not a valid CSS identifier, then you must escape it before using it in a selector, either by calling `CSS.escape()` on the value, or using one of the techniques described in [Escaping characters](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/ident#escaping_characters). See [Escaping attribute values](#escaping_attribute_values) for an example.

    The selectors are applied to the entire document, not just the particular element on which `querySelectorAll()` is called. To restrict the selector to the element on which `querySelectorAll()` is called, include the `:scope` pseudo-class at the start of the selector. See the [selector scope](#selector_scope) example.

### Return value

A non-live `NodeList` containing one `Element` object for
each descendant node that matches at least one of the specified selectors. The elements are in document order — that is, parents before children, earlier siblings before later siblings.

> [!NOTE]
> If the specified `selectors` include a [CSS pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements), the returned list
> is always empty.

### Exceptions

- `SyntaxError` `DOMException`
  - : Thrown if the syntax of the specified `selectors` string is not valid.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/querySelectorAll. Licence: CC BY-SA 2.5, code examples CC0.
