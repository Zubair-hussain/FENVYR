# `@supports` CSS at-rule: Syntax

```css
@supports (<supports-condition>) {
  /* If the condition is true, use the CSS in this block. */
}

@supports (<supports-condition>) and (<supports-condition>) {
  /* If both conditions are true, use the CSS in this block. */
}
```

The `@supports` at-rule consists of a block of statements with a _supports condition._
The conditions can be combined by conjunctions (`and`), disjunctions (`or`), and/or negations (`not`).
The precedence of operators can be defined with parentheses.

Supports conditions can use either a `<property>: <value>` declaration syntax or a `<function()>` syntax.
The following sections describe the use of each type of supports condition.

### Declaration syntax

The declaration syntax checks if a browser supports the specified `<property>: <value>` declaration.
The declaration must be surrounded by parentheses.
The following example returns true if the browser supports the expression `transform-origin: 5% 5%`:

```css
@supports (transform-origin: 5% 5%) {
}
```

### Function syntax

The function syntax checks if a browser supports values or expressions within the function.
The functions supported in the function syntax are described in the following sections.

#### `at-rule()`

This function checks if a browser supports the specified [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules).
The following example returns true and applies the contained CSS styles if the browser supports the `@keyframes` at-rule:

```css
@supports at-rule(@keyframes) {
}
```

#### `selector()`

This function evaluates if a browser supports the specified selector syntax.
The following example returns true and applies the contained CSS styles if the browser supports the [child combinator](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Child_combinator):

```css
@supports selector(h2 > p) {
}
```

#### `font-tech()`

This function checks if a browser supports the specified font technology for layout and rendering.
The following example returns true and applies the contained CSS styles if the browser supports the `COLRv1` font technology:

```css
@supports font-tech(color-COLRv1) {
}
```

The table below describes the font technologies (`<font-tech>`), including color font technologies (`<color-font-tech>`), font feature technologies (`<font-features-tech>`), and other available font technologies that can be queried using the `font-tech()` function:

| Technology                     | Supports                                                                                      |
| :----------------------------- | :-------------------------------------------------------------------------------------------- |
| **`<color-font-tech>`**        |                                                                                               |
| `color-colrv0`                 | Multi-colored glyphs via COLR version 0 table                                                 |
| `color-colrv1`                 | Multi-colored glyphs via COLR version 1 table                                                 |
| `color-svg`                    | SVG multi-colored tables                                                                      |
| `color-sbix`                   | Standard bitmap graphics tables                                                               |
| `color-cbdt`                   | Color bitmap data tables                                                                      |
| **`<font-features-tech>`**     |                                                                                               |
| `features-opentype`            | OpenType `GSUB` and `GPOS` tables                                                             |
| `features-aat`                 | TrueType `morx` and `kerx` tables                                                             |
| `features-graphite`            | Graphite features, namely `Silf`, `Glat`, `Gloc`, `Feat`, and `Sill` tables                   |
| **Other `<font-tech>` values** |                                                                                               |
| `incremental-patch`            | Incremental font loading using the patch subset method                                        |
| `incremental-range`            | Incremental font loading using the range request method                                       |
| `incremental-auto`             | Incremental font loading using method negotiation                                             |
| `variations`                   | Font variations in TrueType and OpenType fonts to control the font axis, weight, glyphs, etc. |
| `palettes`                     | Font palettes by means of `font-palette` to select one of many color palettes in the font     |

#### `font-format()`

This function checks if a browser supports the specified font format for layout and rendering.
The following example returns true and applies the contained CSS styles if the browser supports the `opentype` font format:

```css
@supports font-format(opentype) {
}
```

The following table describes the available formats (`<font-format>` values) that can be queried with this function:

| Format              | Description                     | File extensions |
| :------------------ | :------------------------------ | :-------------- |
| `collection`        | OpenType Collection             | `.otc`, `.ttc`  |
| `embedded-opentype` | Embedded OpenType               | `.eot`          |
| `opentype`          | OpenType                        | `.ttf`, `.otf`  |
| `svg`               | SVG Font (deprecated)           | `.svg`, `.svgz` |
| `truetype`          | TrueType                        | `.ttf`          |
| `woff`              | WOFF 1.0 (Web Open Font Format) | `.woff`         |
| `woff2`             | WOFF 2.0 (Web Open Font Format) | `.woff2`        |

#### `named-feature()`

This function takes one predefined keyword and evaluates if a browser supports the specified named feature. This is to allow for feature support that cannot be tested for using the other `@supports` functions.

```css
@supports named-feature(anchor-position-follows-transform) {
}
```

> [!NOTE]
> More features will be added rarely and only when there is real demand for feature testing something specific that would not be covered by more general testing methods.

- `anchor-position-follows-transforms`
  - : This `named-feature()` checks if the browser supports transform-aware [anchor positioning](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning).
- `single-axis-scroll-container`
  - : This `named-feature()` checks if the browser supports the ability to have single-axis scroll containers, where one axis is either `scroll`, or `auto`, or `hidden` and the other is `clip`.

### The not operator

The `not` operator precedes an expression resulting in the negation of the expression.
The following returns true if the browser's `transform-origin` property considers `10em 10em 10em` **to be invalid:**

```css
@supports not (transform-origin: 10em 10em 10em) {
}
```

As with any operator, the `not` operator can be applied to a declaration of any complexity.
The following examples are both valid:

```css
@supports not (not (transform-origin: 2px)) {
}
@supports (display: grid) and (not (display: inline-grid)) {
}
```

> [!NOTE]
> There is no need to enclose the `not` operator between two parentheses at the top level.
> To combine it with other operators, like `and` and `or`, the parentheses are required.

### The and operator

The `and` operator creates a new expression from the conjunction of two shorter expressions. It returns true only if **both** of the shorter expressions are also true. The following example returns true if and only if the two shorter expressions are simultaneously true:

```css
@supports (display: table-cell) and (display: list-item) {
}
```

Multiple conjunctions can be juxtaposed without the need of more parentheses. The following are both equivalent:

```css
@supports (display: table-cell) and (display: list-item) and (display: contents) {
}
@supports (display: table-cell) and
  ((display: list-item) and (display: contents)) {
}
```

### The or operator

The `or` operator creates a new expression from the disjunction of two shorter expressions. It returns true if **one or both** of the shorter expressions is also true. The following example returns true if at least one of the two shorter expressions is true:

```css
@supports (transform-style: preserve) or (-moz-transform-style: preserve) {
}
```

Multiple disjunctions can be juxtaposed without the need of more parentheses. The following are both equivalent:

```css
@supports (transform-style: preserve) or (-moz-transform-style: preserve) or
  (-webkit-transform-style: preserve) {
}

@supports (transform-style: preserve-3d) or
  (
    (-moz-transform-style: preserve-3d) or
      (-webkit-transform-style: preserve-3d)
  ) {
}
```

> [!NOTE]
> When using both `and` and `or` operators, the parentheses must be used to define the order in which they apply. Otherwise, the condition is invalid and the whole rule is ignored.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@supports. Licence: CC BY-SA 2.5, code examples CC0.
