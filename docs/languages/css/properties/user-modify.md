# `user-modify` CSS property

> This is not standard.

The **`user-modify`** property has no effect in Firefox. It was originally planned to determine whether or not the content of an element can be edited by a user.

> [!WARNING]
> This property has been replaced by the [`contenteditable`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/contenteditable) attribute.

## Syntax

```css
/* Keyword values */
user-modify: read-only;
user-modify: read-write;
user-modify: write-only;

/* Global values */
user-modify: inherit;
user-modify: initial;
user-modify: revert;
user-modify: unset;
```

### Values

This property is specified as one of the following keyword values:

- `read-only`
  - : Default value. Contents are read-only.
- `read-write`
  - : The user is able to read and write contents.
- `read-write-plaintext-only`
  - : Same as `read-write`, but rich text formatting will be lost.
- `write-only`
  - : The user is able to edit the content, but not to read it.

## Formal syntax

## Examples

### HTML

```html
<div class="readwrite">The user is able to change this text.</div>
```

### CSS

```css
.readwrite {
  -moz-user-modify: read-write;
  -webkit-user-modify: read-write;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/user-modify. Licence: CC BY-SA 2.5, code examples CC0.
