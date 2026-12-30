# `<u>` HTML unarticulated annotation (underline) element

The **`<u>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element represents a span of inline text which should be rendered in a way that indicates that it has a non-textual annotation. This is rendered by default as a single solid underline, but may be altered using CSS.

> [!WARNING]
> This element used to be called the "Underline" element in older versions of HTML, and is still sometimes misused in this way. To underline text, you should instead apply a style that includes the CSS `text-decoration` property set to `underline`.

<!-- cSpell:ignore speling corect -->

```html
<p>
  You could use this element to highlight <u>speling</u> mistakes, so the writer
  can <u>corect</u> them.
</p>
```

```css
p {
  margin: 0;
}

u {
  text-decoration: red wavy underline;
}
```

See the [Usage notes](#usage_notes) section for further details on when it's appropriate to use `<u>` and when it isn't.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/u. Licence: CC BY-SA 2.5, code examples CC0.
