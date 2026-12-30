# `wrap-inside` CSS property: Examples

### Basic usage

This example demonstrates how to use the `wrap-inside` property to keep a phrase on one line by avoiding line breaks inside it.

#### HTML

We include two boxes containing the same text. The date in each box is wrapped in a `<span>` element. Each box has a different class, which we use to apply different `wrap-inside` values.

```html
<div class="container">
  <p class="auto">
    The conference takes place on
    <span class="date">Saturday 14 November</span> in the main hall.
  </p>
  <p class="avoid">
    The conference takes place on
    <span class="date">Saturday 14 November</span> in the main hall.
  </p>
</div>
```

#### CSS

We set the paragraphs to be `20ch` wide, and give the dates a `background-color`. The first box uses the default value of `auto`, and the second box sets `wrap-inside: avoid` on the date. The other styles are hidden for brevity.

```css
p {
  width: 20ch;
}

.date {
  background-color: wheat;
}

.avoid .date {
  wrap-inside: avoid;
}
```

```css
.container {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
}

p {
  margin: 0;
  padding: 0.5rem;
  border: 2px dashed #999999;
  font-size: 1.25rem;
}
```

```css
@layer no-support {
  @supports not (wrap-inside: avoid) {
    body::before {
      content: "Your browser doesn't support the wrap-inside property";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
      margin-bottom: 1rem;
    }
  }
}
```

#### Result

In the first box, the browser breaks lines when needed, so the date may be split across two lines.

In the second box, the browser avoids breaking inside the date. Instead, it breaks the line before the date, so the whole date appears on one line.

### Comparing with `white-space: nowrap`

This example demonstrates the effects of `wrap-inside: auto` and `wrap-inside: avoid` while comparing these to `white-space: nowrap`.

#### HTML

We include three paragraphs with identical content, including a phrase that is too long to fit on one line. The only difference between the paragraphs is their class names.

```html
<div class="container">
  <p class="default">
    Our address is
    <span class="address">123 Long Street, Springfield, Anytown</span>.
  </p>
  <p class="avoid">
    Our address is
    <span class="address">123 Long Street, Springfield, Anytown</span>.
  </p>
  <p class="nowrap">
    Our address is
    <span class="address">123 Long Street, Springfield, Anytown</span>.
  </p>
</div>
```

#### CSS

We set the paragraphs to be `20ch` wide, and give the address a `background-color`. The first box uses the default value of `auto`. The second box sets `wrap-inside: avoid` on the address, and the last box sets `white-space: nowrap` on the address. The other styles are hidden for brevity.

```css
p {
  width: 20ch;
}

.address {
  background-color: wheat;
}

.avoid .address {
  wrap-inside: avoid;
}

.nowrap .address {
  white-space: nowrap;
}
```

```css
.container {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
}

p {
  margin: 0;
  padding: 0.5rem;
  border: 2px dashed #999999;
  font-size: 1.25rem;
}
```

```css
@layer no-support {
  @supports not (wrap-inside: avoid) {
    body::before {
      content: "Your browser doesn't support the wrap-inside property";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
      margin-bottom: 1rem;
    }
  }
}
```

#### Result

In the first box, which uses the default value of `auto`, the browser breaks lines between words wherever needed, so the address starts on the first line.

In the second box, the address can't fit on any line, so `wrap-inside: avoid` can't keep it together. Instead, the browser starts the address on a new line, and only breaks inside it where it has to, so that it doesn't overflow the box.

In the last box, `white-space: nowrap` prevents any line break inside the address, so it overflows the box.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/wrap-inside. Licence: CC BY-SA 2.5, code examples CC0.
