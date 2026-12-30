# `<acronym>` HTML acronym or abbreviation element

The **`<acronym>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element allows authors to clearly indicate a sequence of characters that compose an acronym or abbreviation for a word.

> [!WARNING]
> Don't use this element. Use the `<abbr>` element instead.

## Attributes

This element only has [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes), which are common to all elements.

## DOM Interface

This element implements the `HTMLElement` interface.

## Examples

```html
<p>
  The <acronym title="World Wide Web">WWW</acronym> is only a component of the
  Internet.
</p>
```

### Result

## Default styling

Though the purpose of this tag is purely for the convenience of the author, its default styling varies from one browser to another:

- Opera, Firefox, Chrome, and some others add a dotted underline to the content of the element.
- A few browsers not only add a dotted underline, but also put it in small caps; to avoid this styling, adding something like `font-variant: none` in the CSS takes care of this case.

It is therefore recommended that web authors either explicitly style this element, or accept some cross-browser variation.

<!-- ## Technical summary -->

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/acronym. Licence: CC BY-SA 2.5, code examples CC0.
