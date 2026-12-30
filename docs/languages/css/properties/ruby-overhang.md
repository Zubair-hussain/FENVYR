# `ruby-overhang` CSS property

The **`ruby-overhang`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies whether or not a `<ruby>` annotation is permitted to overhang any surrounding text.

```css
ruby-overhang: auto;
```

```css
ruby-overhang: spaces;
```

```css
ruby-overhang: none;
```

```html
<section id="default-example">
  <p id="example-element">
    あの<ruby>表<rp>(</rp><rt>ひょう</rt><rp>)</rp></ruby
    ><ruby>現<rp>(</rp><rt>げん</rt><rp>)</rp></ruby>は面白い。
  </p>
</section>
```

```css
#default-example {
  font-size: 2em;
}

rt {
  font-size: 0.8em;
}
```

## Syntax

```css
/* Keyword values */
ruby-overhang: auto;
ruby-overhang: spaces;
ruby-overhang: none;

/* Global values */
ruby-overhang: inherit;
ruby-overhang: initial;
ruby-overhang: revert;
ruby-overhang: revert-layer;
ruby-overhang: unset;
```

### Values

This property is specified as one of the following keyword values:

- `auto`
  - : The default value. When a ruby annotation container is longer than its corresponding base container, the annotation may partially overlap adjacent text.
    The browser determines whether to overhang, and by how much.
- `spaces`
  - : The ruby annotation text doesn't extend past any part of adjacent base containers, except for adjacent spaces.
- `none`
  - : Behaves as `spaces`; a legacy alias kept for backwards compatibility.

## Description

The `ruby-overhang` property controls whether ruby annotation text boxes (`<rt>`) may overlap adjacent text outside their `<ruby>` container boxes.

When ruby annotation text is not allowed to overhang — due to a `ruby-overhang` value of `spaces` — the `<ruby>` element behaves like an inline box, as if its `display` property were set to `inline` with only its own contents rendered within its boundaries and adjacent container content not crossing the boundary box. The only exception is [space characters](https://drafts.csswg.org/css-ruby-1/#ruby-overhang:~:text=For%20this%20purpose%2C%20spaces%20are%20any%20of%20the%20following) at the edges of adjacent containers — the ruby text will still overlap those. If the overhanging ruby text (`<rt>`) is wider than the ruby content it is annotating, equal space is added on both sides of the `<ruby>` content to account for the overhanging text.

When the default `auto` value is set, `<rt>` element content can overhang, so it may overlap part of the `<ruby>` container box, partially rendering over or under surrounding inline-level content. The `<rt>` content will not overhang if doing so would overlap adjacent `<rt>` elements or elements with a `display` value resolving to `ruby-base` or `ruby-text`.

## Formal definition

## Formal syntax

## Examples

### Ruby overhanging base text

This example demonstrates the effect of the `ruby-overhang` value `spaces`.

#### HTML

We include two paragraphs with identical `<ruby>` content and structures, but different class names.

```html
<h2><code>ruby-overhang: auto</code></h2>

<p class="auto">
  あの<ruby>表<rp>(</rp><rt>ひょう</rt><rp>)</rp></ruby
  ><ruby>現<rp>(</rp><rt>げん</rt><rp>)</rp></ruby>は面白い。
</p>

<h2><code>ruby-overhang: spaces</code></h2>

<p class="spaces">
  あの<ruby>表<rp>(</rp><rt>ひょう</rt><rp>)</rp></ruby
  ><ruby>現<rp>(</rp><rt>げん</rt><rp>)</rp></ruby>は面白い。
</p>
```

#### CSS

We explicitly set the default value on the first paragraph, specifying `ruby-overhang: auto`. We set `ruby-overhang: spaces` on the second paragraph, preceded by `ruby-overhang: none` as a fallback for browsers that don't support `spaces`:

```css
p {
  font-size: 40px;
  display: block;
  margin: 0.5rem;
}

h2 {
  margin-left: 0.5rem;
}

rt {
  font-size: 28px;
}

h2 {
  margin-bottom: 40px;
}
```

```css
.auto {
  ruby-overhang: auto;
}
.spaces {
  ruby-overhang: none;
  ruby-overhang: spaces;
}
```

We include a red `2px outline` on the `<rt>` elements to highlight the text annotation, and outlines and background colors on the `<p>` and `<ruby>` elements so that you can see exactly where their boundaries are and the spacing differences due to the `ruby-overhang` values:

```css
rt {
  outline: 2px solid red;
}

p {
  background: cornsilk;
  outline: 1px solid lightcoral;
}

ruby {
  background: aliceblue;
  outline: royalblue 1px solid;
}
```

#### Results

In the second paragraph, where `ruby-overhang` is set to `spaces`, the annotation text does not overlap boxes adjacent to the base ruby text.

By contrast, in the first paragraph, where `ruby-overhang` is set to the default `auto` value, the red box encasing the ruby text overlaps the non-`<ruby>` content.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/ruby-overhang. Licence: CC BY-SA 2.5, code examples CC0.
