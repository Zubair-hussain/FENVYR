# `-webkit-touch-callout` CSS property

> This is not standard.

The `-webkit-touch-callout` [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property controls the display of the default callout shown when you touch and hold a touch target.

When a target is touched and held on iOS, Safari displays a callout information about the link. This property allows disabling that behavior.

## Syntax

```css
/* Keyword values */
-webkit-touch-callout: default;
-webkit-touch-callout: none;

/* Global values */
-webkit-touch-callout: initial;
-webkit-touch-callout: inherit;
-webkit-touch-callout: revert;
-webkit-touch-callout: revert-layer;
-webkit-touch-callout: unset;
```

### Values

This property is specified as one of the following keyword values:

- `default`
  - : The default callout is displayed.
- `none`
  - : The callout is disabled.

## Formal definition

## Formal syntax

## Examples

### Turn off touch callout

```css
.example {
  -webkit-touch-callout: none;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-webkit-touch-callout. Licence: CC BY-SA 2.5, code examples CC0.
