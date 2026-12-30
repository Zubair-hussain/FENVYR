# Using CSS typed arithmetic: Why is the behavioral update useful?

Being able to divide one typed value by another of the same type may not sound very significant at first, but it enables useful associations between different values that can be used to create responsive UI features.

The key to all of this is being able to represent values in a unitless form via divisions like this one:

```css
--viewport-width-in-pixels: calc(100vw / 1px);
```

The result is a `number` representing the viewport width in pixels as a unitless value. This can be used anywhere a number is valid, including other `calc()` functions. You can dynamically vary other property values based on this value, regardless of what units they have.

For example, the unitless value can be immediately transferred to `opacity`:

```css
opacity: calc(var(--viewport-width-in-pixels) / 1000 - 0.5);
```

You can multiply it by a value such as `1deg` to create an `&lt;angle>` value:

```css
rotate: calc(var(--viewport-width-in-pixels) * 1deg);
```

You can multiply it by a value such as `1rem` to create a `&lt;length>` value:

```css
font-size: calc(var(--viewport-width-in-pixels) * 1rem / 200);
```

Let's walk through some examples to show how CSS typed arithmetic can be useful.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic. Licence: CC BY-SA 2.5, code examples CC0.
