# CSSStyleSheet

The **`CSSStyleSheet`** interface represents a single [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) stylesheet, and lets you inspect and modify the list of rules contained in the stylesheet. It inherits properties and methods from its parent, `StyleSheet`.

A stylesheet consists of a collection of `CSSRule` objects representing each of the rules in the stylesheet. The rules are contained in a `CSSRuleList`, which can be obtained from the stylesheet's `cssRules` property.

For example, one rule might be a `CSSStyleRule` object containing a style such as:

```css
h1,
h2 {
  font-size: 16pt;
}
```

Another rule might be an _at-rule_ such as `@import` or `@media`, and so forth.

See the [Obtaining a StyleSheet](#obtaining_a_stylesheet) section for the various ways a `CSSStyleSheet` object can be obtained. A `CSSStyleSheet` object can also be directly constructed. The constructor, and the `CSSStyleSheet.replace()`, and `CSSStyleSheet.replaceSync()` methods are newer additions to the specification, enabling _Constructable Stylesheets_.

To apply a `CSSStyleSheet` to a document or shadow root, assign it to the `Document.adoptedStyleSheets` or `ShadowRoot.adoptedStyleSheets` property, respectively.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSStyleSheet. Licence: CC BY-SA 2.5, code examples CC0.
