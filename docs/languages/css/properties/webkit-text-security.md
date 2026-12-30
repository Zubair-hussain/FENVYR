# `-webkit-text-security` CSS property

> This is not standard.

**`-webkit-text-security`** is a non-standard CSS property that obfuscates characters in a `<form>` field (such as `<input>` or `<textarea>`) by replacing them with a shape. It only affects fields that are _not_ of `type=password`.

## Syntax

```css
-webkit-text-security: circle;
-webkit-text-security: disc;
-webkit-text-security: square;
-webkit-text-security: none;

/* Global values */
-webkit-text-security: inherit;
-webkit-text-security: initial;
-webkit-text-security: revert;
-webkit-text-security: revert-layer;
-webkit-text-security: unset;
```

## Formal syntax

## Examples

### Obscuring a text input

Try typing in the field below. If your browser supports this property, the characters should be visually replaced with squares.

#### HTML

```html
<label for="name">Name:</label> <input type="text" name="name" id="name" />
```

#### CSS

```css
input {
  -webkit-text-security: square;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-webkit-text-security. Licence: CC BY-SA 2.5, code examples CC0.
