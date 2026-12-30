# `attr()` CSS function: Syntax

```css
/* Basic usage */
attr(data-count)
attr(href)

/* With type */
attr(data-width px)
attr(data-size rem)
attr(data-name raw-string)
attr(id type(<custom-ident>))
attr(data-count type(<number>))
attr(data-size type(<length> | <percentage>))

/* With fallback */
attr(data-count type(<number>), 0)
attr(data-width px, inherit)
attr(data-something, "default")

/* With namespace */
attr(color|myAttr type(*), red)
```

### Parameters

The `attr()` function's syntax is as follows:

```plain
attr(<attr-name> <attr-type>? , <fallback-value>?)
```

The parameters are:

- `<attr-name>`
  - : The attribute name whose value should be retrieved from the selected HTML element(s).
    - Namespaces
      - : The attribute name can contain a [`namespace`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Namespaces) which allows the targeting elements of [XML](https://developer.mozilla.org/en-US/docs/Web/XML)-based markup languages such as [SVG](https://developer.mozilla.org/en-US/docs/Web/SVG) or [MathML](https://developer.mozilla.org/en-US/docs/Web/MathML).

        ```css
        @namespace svg url("http://www.w3.org/2000/svg");
        a {
          fill: attr(svg|myAttr type(*), green);
        }
        ```

        > [!NOTE]
        > If no namespace is specified (just an identifier is given, like `attr(foo)`), the null namespace is implied. This is usually what's desired, as namespaced attributes are rare. As with attribute selectors, the case-sensitivity of `<attr-name>` depends on the document language.

- `<attr-type>`
  - : Specifies how the attribute value is parsed into a CSS value. This can be the `raw-string` keyword, a `type()` function, or a CSS dimension unit (specified using an `<attr-unit>` identifier). When omitted, it defaults to `raw-string`.
    - `raw-string`
      - : The `raw-string` keyword causes the attribute's literal value to be treated as the value of a CSS string, with no CSS parsing performed (including CSS escapes, whitespace removal, comments, etc.). The `<fallback-value>` is only used if the attribute is omitted; specifying an empty value doesn't trigger the fallback.

        ```css
        attr(data-name raw-string, "stranger")
        ```

        > [!NOTE]
        > This keyword was originally named and supported in Chromium browsers as `string`. Both keywords will be supported briefly, for backward compatibility purposes.

    - `type()`
      - : The `type()` function takes a `<syntax>` as its argument that specifies what data type to parse the value into.
        > [!NOTE]
        > For [security reasons](#limitations_and_security) `&lt;url&gt;` is not allowed as an `attr()` data type.

    - `<attr-unit>`
      - : The `<attr-unit>` identifier specifies the unit a numeric value should have (if any). It can be the `%` character (percentage) or a [CSS distance unit](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types#distance_units) such as `px`, `rem`, `deg`, `s`, etc.

        ```css
        attr(data-size rem)
        attr(data-width px, inherit)
        attr(data-rotation deg)
        ```

- `<fallback-value>`
  - : The value to be used if the specified attribute is missing or contains an invalid value.

### Return value

The return value of `attr()` is the value of the HTML attribute whose name is `<attr-name>` parsed as the given `<attr-type>` or parsed as a CSS string.

When an `<attr-type>` is set, `attr()` will try to parse the attribute into that specified `<attr-type>` and return it. If the attribute cannot be parsed into the given `<attr-type>`, the `<fallback-value>` will be returned instead. When no `<attr-type>` is set, the attribute will be parsed into a CSS string.

If no `<fallback-value>` is set, the return value will default to an empty string when no `<attr-type>` is set or the [guaranteed-invalid value](https://developer.mozilla.org/en-US/docs/Glossary/guaranteed_invalid_value) when an `<attr-type>` is set.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/attr. Licence: CC BY-SA 2.5, code examples CC0.
