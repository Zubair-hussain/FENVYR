# `-moz-user-focus` CSS property

> This is not standard.

The **`-moz-user-focus`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property is used to indicate whether an element can have the focus.

By setting its value to `ignore`, you can disable focusing the element, which means that the user will not be able to activate the element, and the element will be skipped in the tab sequence.
The default is `none`, which disables focusing on the element and removes focus on other elements if there is an attempt to select the element.

## Syntax

```css
/* Keyword values */
-moz-user-focus: none;
-moz-user-focus: normal;
-moz-user-focus: ignore;

/* Global values */
-moz-user-focus: inherit;
-moz-user-focus: initial;
-moz-user-focus: unset;
```

### Values

This property is specified as one of the following keyword values:

- `ignore`
  - : The element does not accept keyboard focus and will be skipped in the tab order.
- `normal`
  - : The element can accept keyboard focus.
- `none`
  - : The element does not accept keyboard focus.
    Attempting to select the element removes focus from any other element.

## Formal definition

## Formal syntax

## Examples

### HTML

```html
<input class="ignored" value="The user cannot focus on this element." />
```

### CSS

```css
.ignored {
  -moz-user-focus: ignore;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-moz-user-focus. Licence: CC BY-SA 2.5, code examples CC0.
