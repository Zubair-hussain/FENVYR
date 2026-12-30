# Introduction to text shadows

You can apply shadows to your text by using the `text-shadow` property. This property accepts a comma-separated list of shadow values. Each shadow requires at least two `length` values but can include up to three `<length>` values and one `color` value.

```css
text-shadow: 1px 3px;
text-shadow: 1px -2px 3px white;
text-shadow:
  5px 5px mediumblue,
  10px 10px magenta,
  15px 15px rebeccapurple;
```

To remove any shadow from the text, use the keyword `none`.

```css
text-shadow: none;
```

In this guide, we look at the components of text shadows and how you can apply multiple text shadows to an element.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Text_decoration/Text_shadows. Licence: CC BY-SA 2.5, code examples CC0.
