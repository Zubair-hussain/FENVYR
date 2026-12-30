# `counter-reset` CSS property

The **`counter-reset`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property creates named [CSS counters](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles/Using_counters) and initializes their values. It can create both regular and reversed counters.

```css
counter-reset: none;
```

```css
counter-reset: chapter-count 0;
```

```css
counter-reset: chapter-count;
```

```css
counter-reset: chapter-count 5;
```

```css
counter-reset: chapter-count -5;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="chapters">
    <h1>Alice's Adventures in Wonderland</h1>
    <h2>Down the Rabbit-Hole</h2>
    <h2 id="example-element">The Pool of Tears</h2>
    <h2>A Caucus-Race and a Long Tale</h2>
    <h2>The Rabbit Sends in a Little Bill</h2>
  </div>
</section>
```

```css
#default-example {
  text-align: left;
  counter-reset: chapter-count;
}

#example-element {
  background-color: lightblue;
  color: black;
}

h2 {
  counter-increment: chapter-count;
  font-size: 1em;
}

h2::before {
  content: "Chapter " counters(chapter-count, ".") ": ";
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/counter-reset. Licence: CC BY-SA 2.5, code examples CC0.
