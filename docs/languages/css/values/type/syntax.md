# `type()` CSS function: Syntax

```css
/* Single value */
type(<color>)
type(auto)

/* "|" combinator for multiple types */
type(<length> | <percentage>)

/* Space-separated list of values */
type(<color>+)

/* Comma-separated list of values */
type(<length>#)

/* Multiple keywords */
type(red | blue | green)

/* Combination of data type and keyword */
type(<percentage> | auto)

/* Universal syntax value */
type(*)
```

### Parameters

The `type()` function's syntax is as follows:

```plain
type(<syntax>)
```

The `<syntax>` parameter is an expression defining the data type. This can take the following forms:

- `<ident>`
  - : A CSS keyword value, written without angle brackets.

- `<syntax-type>`
  - : A type name, written in angle brackets, representing a CSS data type. The following data types are supported:
    - `<angle>`
      - : Accepts any valid `angle` value.
    - `<color>`
      - : Accepts any valid `&lt;color&gt;` value.
    - `<custom-ident>`
      - : Accepts any valid `&lt;custom-ident&gt;` value.
    - `<image>`
      - : Accepts any valid `image` value.
    - `<integer>`
      - : Accepts any valid `&lt;integer&gt;` value.
    - `<length>`
      - : Accepts any valid `&lt;length&gt;` value.
    - `<length-percentage>`
      - : Accepts any valid `&lt;length&gt;` or `&lt;percentage&gt;` value and any valid `calc()` expression combining `<length>` and `<percentage>` values.
    - `<number>`
      - : Accepts any valid `&lt;number&gt;` value.
    - `<percentage>`
      - : Accepts any valid `&lt;percentage&gt;` value.
    - `<resolution>`
      - : Accepts any valid `resolution` value.
    - `<string>`
      - : Accepts any valid `&lt;string&gt;` value.
    - `<time>`
      - : Accepts any valid `&lt;time&gt;` value.
    - `<transform-function>`
      - : Accepts any valid `&lt;transform-function&gt;` value.
    - `<transform-list>`
      - : Accepts a list of valid `&lt;transform-function&gt;` values. It is equivalent to `"<transform-function>+"`, and may not be followed by a `+` or `#` token.
    - `<url>`
      - : Accepts any valid `&lt;url&gt;` value.

- `*`
  - : The universal syntax.

You can combine `<syntax-type>` values using the following tokens:

- `+`
  - : A space-separated list of values is expected.
- `#`
  - : A comma-separated list of values is expected.

In addition, the `|` token can be used as a separator when specifying multiple values or combining `<ident>` and `<syntax-type>` values for the expected syntax.

### Return value

A data type definition.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/type. Licence: CC BY-SA 2.5, code examples CC0.
