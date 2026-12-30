# `syntax` CSS at-rule descriptor

The **`syntax`** descriptor of the `@property` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules) defines the allowed value types for the registered [CSS custom property](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*).
It controls how the property's specified value is processed to derive the [computed value](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#computed_value).
It is a required descriptor; if missing or invalid, the entire `@property` rule is invalid and ignored.

## Syntax

```css
/* A data type name */
syntax: "<color>";

/* A '|' combinator for multiple data types */
syntax: "<length> | <percentage>";

/* Space-separated list of values */
syntax: "<color>+";

/* Comma-separated list of values */
syntax: "<length>#";

/* Keywords */
syntax: "small | medium | large";

/* Combination of data type and keyword */
syntax: "<length> | auto";

/* Universal syntax value */
syntax: "*";
```

### Values

A string (known as the syntax string) that defines the allowed values.
It can be one of the following:

- One or more syntax component names, which can be:
  - Data type names (written with angle brackets, such as `<color>` or `<length>`)
  - Keywords (written without angle brackets, such as `auto` or `none`)
- The universal syntax `*`, which accepts any valid CSS value.
  It cannot be multiplied or combined with other syntax components.

The syntax component names can be used alone or multiplied and combined in different ways:

- The `+` (space-separated) and `#` (comma-separated) multipliers indicate that a list of values is expected.
  For example, `<color>#` means a comma-separated list of `<color>` values is the expected syntax.

- The vertical line (`|`) combinator can create "or" conditions for the expected syntax.
  For example, `<length> | auto` accepts `<length>` or `auto`, and `<color># | <integer>#` expects a comma-separated list of `<color>` values or a comma-separated list of `<integer>` values.

The following syntax component names are supported:

- `"<angle>"`
  - : Accepts any valid `angle` value.
- `"<color>"`
  - : Accepts any valid `&lt;color&gt;` value.
- `"<custom-ident>"`
  - : Accepts any valid `&lt;custom-ident&gt;` value.
- `"<image>"`
  - : Accepts any valid `image` value.
- `"<integer>"`
  - : Accepts any valid `&lt;integer&gt;` value.
- `"<length>"`
  - : Accepts any valid `&lt;length&gt;` value.
- `"<length-percentage>"`
  - : Accepts any valid `&lt;length&gt;` or `&lt;percentage&gt;` value and any valid `calc()` expression combining `<length>` and `<percentage>` values.
- `"<number>"`
  - : Accepts any valid `&lt;number&gt;` value.
- `"<percentage>"`
  - : Accepts any valid `&lt;percentage&gt;` value.
- `"<resolution>"`
  - : Accepts any valid `resolution` value.
- `"<string>"`
  - : Accepts any valid `&lt;string&gt;` value.
- `"<time>"`
  - : Accepts any valid `&lt;time&gt;` value.
- `"<transform-function>"`
  - : Accepts any valid `&lt;transform-function&gt;` value.
- `"<transform-list>"`
  - : Accepts a list of valid `&lt;transform-function&gt;` values. It is equivalent to `"<transform-function>+"`.
- `"<url>"`
  - : Accepts any valid `&lt;url&gt;` value.

## Formal definition

## Formal syntax

## Examples

### Registering a custom property with type checking

This example shows how to define a custom property `--my-color` that allows only `<color>` values:

```css
@property --my-color {
  syntax: "<color>";
  inherits: false;
  initial-value: #c0ffee;
}
```

Using [JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript) `CSS.registerProperty()`:

```js
window.CSS.registerProperty({
  name: "--my-color",
  syntax: "<color>",
  inherits: false,
  initialValue: "#c0ffee",
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@property/syntax. Licence: CC BY-SA 2.5, code examples CC0.
