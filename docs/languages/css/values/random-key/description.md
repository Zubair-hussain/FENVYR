# `<random-key>` CSS type: Description

The `<random-key>` data type provides a seed value that controls which random functions in a document share a seed value and which get distinct values.

Random base values work like [seeds for randomness](https://developer.mozilla.org/en-US/docs/Glossary/RNG). They are starting numbers that are used to generate random results. When multiple functions share the same seed, their results vary together in a predictable pattern. When they have different base values, their results are completely independent of each other.

The `<random-key>` data type is used as a parameter in random functions to control how random base values are shared. It can be `auto`, a scope keyword (`element-scoped`, `property-scoped`, or `property-index-scoped`), a custom `dashed-ident`, `fixed <number>`, or a `<dashed-ident>` paired with a scope keyword.

### The `auto` keyword

The `auto` value is the default, which causes random cache names and results to vary across every `random()` instance in a multi-component value, across different properties, and across different elements. This is equivalent to specifying `element-scoped property-index-scoped`.

When `<random-key>` is set to `auto`, or omitted (defaulting to `auto`), the user agent auto-generates a seed name, or _generated value sharing identifier_, following consistent rules based on property name and order. This can cause random base value sharing. Multiple random functions can end up with the same seed name and, therefore, the same random base value.

```css
.a,
.b,
.c {
  width: random(auto, 10px, 200px);
  height: random(auto, 10px, 200px);
  border-color: random-item(auto, red, pink, coral, maroon, magenta);
  color: random-item(auto, red, pink, coral, maroon, magenta);
}
```

In this example, the elements `.a`, `.b`, and `.c` each get independent values for each property, and the properties are independent of each other.

### The `element-scoped` keyword

The `element-scoped` keyword gives each element its own base value, per property. This parameter adds an element-specific identifier to the random cache name, so if applied over multiple properties (e.g., `width` and `height`), both properties use the same value, but each element (e.g., `<div>`) gets different random values.

```html
<div class="container">
  <div class="a">A</div>
  <div class="b">B</div>
  <div class="c">C</div>
</div>
```

```css
.a,
.b,
.c {
  width: random(element-scoped, 10px, 200px);
  height: random(element-scoped, 10px, 200px);
  border-color: random-item(element-scoped, red, pink, coral, maroon, magenta);
  color: random-item(element-scoped, red, pink, coral, maroon, magenta);
}
```

In this example, each of the elements `.a`, `.b`, and `.c` gets the same value for `width` and `height`, but they are different for each element. The border will also be the same color as the text in each case, but each box's colors are different.

### The `property-scoped` keyword

The `property-scoped` keyword adds the property name to the random cache name, so if applied over multiple properties (e.g., `width` and `height`), each property gets a different random value, but each element (e.g., `<div>`) uses the same random values.

```css
.a,
.b,
.c {
  border: solid 10px;
  width: random(property-scoped, 10px, 200px);
  height: random(property-scoped, 10px, 200px);
  border-color: random-item(property-scoped, red, pink, coral, maroon, magenta);
  color: random-item(property-scoped, red, pink, coral, maroon, magenta);
}
```

In this example, the `property-scoped` keyword makes `.a`, `.b`, and `.c` identical rectangles, since every element gets the same `width`, `height`, `border-color`, and `color` values, but the dimensions and color values are independent of each other.

### The `property-index-scoped` keyword

The `property-index-scoped` keyword adds the property name and the index of the `random()` function among all random functions used in the same property value to the random cache name, so multiple instances in the same declaration each get different random values. The `property-index-scoped` keyword works like `property-scoped`, but provides different seeds for each position within a shorthand property.

The `property-index-scoped` keyword is useful in shorthands, where each position needs its own shared value:

```css
.a,
.b,
.c {
  border-width: random(property-index-scoped, 5px, 40px)
    random(property-index-scoped, 5px, 40px)
    random(property-index-scoped, 5px, 40px)
    random(property-index-scoped, 5px, 40px);
  border-style: random-item(
      property-index-scoped,
      dotted,
      dashed,
      solid,
      double
    )
    random-item(property-index-scoped, dotted, dashed, solid, double)
    random-item(property-index-scoped, dotted, dashed, solid, double)
    random-item(property-index-scoped, dotted, dashed, solid, double);
  border-color: random-item(
      property-index-scoped,
      red,
      pink,
      coral,
      maroon,
      magenta
    )
    random-item(property-index-scoped, red, pink, coral, maroon, magenta)
    random-item(property-index-scoped, red, pink, coral, maroon, magenta)
    random-item(property-index-scoped, red, pink, coral, maroon, magenta);
}
```

```css
.container {
  display: flex;
  gap: 1em;
}
div div {
  background-color: white;
  color: black;
  font-size: 3rem;
  padding: 1em;
  border: 5px solid green;
}

@layer no-support {
  @supports not (border-color: random-item(auto, red, blue)) {
    body::before {
      content: "Your browser doesn't support the random-item() function";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
      margin-bottom: 1rem;
    }
  }
}
```

All three elements get the same top border, the same right border, and so on, but each of the four borders is independent of the others.

### Custom identifiers

The seed can also be a `dashed-ident`. This specifies a custom name for the random cache key (e.g., `--my-random-key`). When used alone, the same random base value is shared across all elements and properties that use the same identifier. When combined with a `*-scoped` keyword, the sharing behavior is determined by the keyword.

Used alone, the `<dashed-ident>` shares its base value globally: any usage in a random function call anywhere in the document with the same identifier will get the same result. For example, if you use identical `random()` functions — using the same `--custom-name` with the same minimum and maximum values — on different properties, all the functions will return the same values. Similarly, if you use the same `<dashed-ident>` in a `random-item()` function with the same list of options, all functions will return the same item.

```css
.a,
.b,
.c {
  border-style: solid;
  width: random(--custom-name, 50px, 200px);
  height: random(--custom-name, 50px, 200px);
  border-width: calc(random(--custom-name, 50px, 200px) / 10);
  padding: calc(random(--custom-name, 50px, 200px) / 10);
  border-color: random-item(--custom-name, red, pink, coral, maroon, magenta);
  color: random-item(--custom-name, red, pink, coral, maroon, magenta);
}
```

This makes `.a`, `.b`, and `.c` identical squares, since every `width` and `height` resolves to the same value, with the padding and border being `10%` of that value, and the `color` will be the same as the `border-color`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/random-key. Licence: CC BY-SA 2.5, code examples CC0.
