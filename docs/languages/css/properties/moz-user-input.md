# `-moz-user-input` CSS property

> This is not standard.

In Mozilla applications, **`-moz-user-input`** determines if an element will accept user input.

As of Firefox 60, this property can no longer grant an element the ability to accept user input if it normally does not. It may only be used to disable user input.

The `user-input` property is currently not on a standards track.

## Syntax

```css
/* Keyword values */
-moz-user-input: auto;
-moz-user-input: none;

/* Global values */
-moz-user-input: inherit;
-moz-user-input: initial;
-moz-user-input: unset;
```

### Values

This property is specified as one of the following keyword values:

- `auto`
  - : The element will respond to user input if it normally takes user input, such as a `<textarea>`.
- `none`
  - : The element does not respond to user input, and it does not become `:active`.

## Formal definition

## Formal syntax

## Examples

### Disabling user input for an element

```css
input.example {
  /* The user will be able to select the text, but not change it. */
  -moz-user-input: none;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-moz-user-input. Licence: CC BY-SA 2.5, code examples CC0.
