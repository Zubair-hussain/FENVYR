# Use data attributes: CSS access

Note that, as data attributes are plain HTML attributes, you can even access them from [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS). For example to show the parent data on the article you can use [generated content](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content) in CSS with the `attr()` function:

```css
article::before {
  content: attr(data-parent);
}
```

You can also use the [attribute selectors](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Attribute_selectors) in CSS to change styles according to the data:

```css
article[data-columns="3"] {
  width: 400px;
}
article[data-columns="4"] {
  width: 600px;
}
```

Data values are strings. Number values must be quoted in the selector for the styling to take effect.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/How_to/Use_data_attributes. Licence: CC BY-SA 2.5, code examples CC0.
