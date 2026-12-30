# `suffix` CSS at-rule descriptor

The **`suffix`** descriptor of the `@counter-style` rule specifies content that will be added to the end of the marker representation.

## Syntax

```css
/* <symbol> value: string, image, or identifier  */
suffix: "";
suffix: ") ";
suffix: url("bullet.png");
```

### Values

The **`suffix`** descriptor takes as its value a single `<symbol>`:

- `<symbol>`
  - : Specifies a `<symbol>` that is appended to the marker representation. It may be a `&lt;string&gt;`, `image`, or `&lt;custom-ident&gt;`.

## Formal definition

## Formal syntax

## Examples

### Setting a suffix for a counter

#### HTML

```html
<ul class="choices">
  <li>One</li>
  <li>Two</li>
  <li>Three</li>
  <li>None of the above</li>
</ul>
```

#### CSS

```css
@counter-style options {
  system: fixed;
  symbols: A B C D;
  suffix: ") ";
}

.choices {
  list-style: options;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@counter-style/suffix. Licence: CC BY-SA 2.5, code examples CC0.
