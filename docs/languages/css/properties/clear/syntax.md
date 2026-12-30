# `clear` CSS property: Syntax

```css
/* Keyword values */
clear: none;
clear: left;
clear: right;
clear: both;
clear: inline-start;
clear: inline-end;

/* Global values */
clear: inherit;
clear: initial;
clear: revert;
clear: revert-layer;
clear: unset;
```

### Values

This property is specified as one of the following keyword values:

- `none`
  - : Is a keyword indicating that the element is _not_ moved down to clear past floating elements.
- `left`
  - : Is a keyword indicating that the element is moved down to clear past _left_ floats.
- `right`
  - : Is a keyword indicating that the element is moved down to clear past _right_ floats.
- `both`
  - : Is a keyword indicating that the element is moved down to clear past _both_ left and right floats.
- `inline-start`
  - : Is a keyword indicating that the element is moved down to clear floats on _start side of its containing block_, that is the _left_ floats on ltr scripts and the _right_ floats on rtl scripts.
- `inline-end`
  - : Is a keyword indicating that the element is moved down to clear floats on _end side of its containing block_, that is the _right_ floats on ltr scripts and the _left_ floats on rtl scripts.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/clear. Licence: CC BY-SA 2.5, code examples CC0.
