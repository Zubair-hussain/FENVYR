# `::-moz-list-bullet` CSS pseudo-element

> This is not standard.
> This is experimental.

The **`::-moz-list-bullet`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) is a [Mozilla extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Mozilla_extensions) that represents the marker (typically a bullet) of a list item (`<li>`) in an unordered list (`<ul>`).

## Syntax

```css
li::-moz-list-bullet {
  /* ... */
}
```

## Examples

### Styling list item markers

#### HTML

```html
<ul>
  <li>Item 1</li>
  <li>Item 2</li>
  <li>Item 3</li>
</ul>
```

#### CSS

```css
::-moz-list-bullet {
  color: red;
  font-size: 1.5em;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::-moz-list-bullet. Licence: CC BY-SA 2.5, code examples CC0.
