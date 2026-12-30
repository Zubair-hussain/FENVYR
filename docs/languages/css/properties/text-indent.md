# `text-indent` CSS property

The **`text-indent`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the length of empty space (indentation) that is put before lines of text in a block.

```css
text-indent: 0;
```

```css
text-indent: 30%;
```

```css
text-indent: -3em;
```

```css
text-indent: 3em each-line;
```

```css
text-indent: 3em hanging;
```

```css
text-indent: 3em hanging each-line;
```

```html
<section id="default-example">
  <div id="example-element">
    <p>
      This text is contained within a single paragraph. This paragraph is two
      sentences long.
    </p>
    <p>
      This is a new paragraph. There is a line break element
      <code>&lt;br&gt;</code> after this sentence.<br />There it is! Notice how
      it affects the indentation.
    </p>
  </div>
</section>
```

```css
section {
  font-size: 1.25em;
  background-color: darkslateblue;
  align-items: start;
}

#example-element {
  text-align: left;
  margin-left: 3em;
  background-color: slateblue;
  color: white;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-indent. Licence: CC BY-SA 2.5, code examples CC0.
