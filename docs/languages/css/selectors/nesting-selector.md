# & nesting selector

The CSS **`&` nesting selector** explicitly states the relationship between parent and child rules when using [CSS nesting](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Nesting). It makes the nested child rule selectors _relative to the parent element_. Without the `&` nesting selector, the child rule selector selects child elements. The child rule selectors have the same [specificity](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Nesting/Nesting_and_specificity) weight as if they were within `:is()`.

> [!NOTE]
> _Child rule_ does not mean _child element selector_. A child rule can target parent element or child elements depending on use of the `&` nesting selector.

If not used in nested style rule, the `&` nesting selector represents the [scoping root](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/:scope).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/Nesting_selector. Licence: CC BY-SA 2.5, code examples CC0.
