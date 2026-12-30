# `-webkit-box-reflect` CSS property

> This is not standard.

The **`-webkit-box-reflect`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property lets you reflect the content of an element in one specific direction.

## Syntax

```css
/* Direction values */
-webkit-box-reflect: above;
-webkit-box-reflect: below;
-webkit-box-reflect: left;
-webkit-box-reflect: right;

/* Offset value */
-webkit-box-reflect: below 10px;

/* Mask value */
-webkit-box-reflect: below 0 linear-gradient(transparent, white);

/* Global values */
-webkit-box-reflect: inherit;
-webkit-box-reflect: initial;
-webkit-box-reflect: revert;
-webkit-box-reflect: revert-layer;
-webkit-box-reflect: unset;
```

### Values

This property is specified as a space-separated list of the following values:

- `above`_,_ `below`_,_ `right`_,_ `left`
  - : Are keywords indicating in which direction the reflection is to happen.
- `&lt;length&gt;`
  - : Indicates the size of the reflection.
- `image`
  - : Describes the mask to be applied to the reflection.

## Formal definition

## Formal syntax

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-webkit-box-reflect. Licence: CC BY-SA 2.5, code examples CC0.
