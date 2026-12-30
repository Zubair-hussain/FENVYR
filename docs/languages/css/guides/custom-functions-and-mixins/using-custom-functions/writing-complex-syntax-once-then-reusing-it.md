# Using CSS custom functions: Writing complex syntax once, then reusing it

A key use case for CSS functions is to define a complex section of syntax once, and be able to reuse it multiple times with a much simpler function call.

Our [gradient-function](https://mdn.github.io/dom-examples/css-custom-functions/gradient-function/) example (see the [source code](https://github.com/mdn/dom-examples/tree/main/css-custom-functions/gradient-function)) provides an example of this. It features a function called `--shippo-pattern()` that accepts length and color arguments, and returns a complex `background` value featuring multiple `radial-gradient()` backgrounds:

```css
@function --shippo-pattern(--size <length>, --tint <color>) {
  result:
    radial-gradient(closest-side, transparent 98%, rgb(0 0 0 / 0.3) 99%) 0 0 /
      var(--size) var(--size),
    radial-gradient(closest-side, transparent 98%, rgb(0 0 0 / 0.3) 99%)
      calc(var(--size) / 2) calc(var(--size) / 2) / var(--size) var(--size)
      var(--tint);
}
```

With this function defined, we can now create variants of this background value with different color tints and circle sizes:

```css
#one {
  background: --shippo-pattern(100px, #ddeeff);
}

#two {
  background: --shippo-pattern(3.5rem, lime);
}

#three {
  background: --shippo-pattern(10vw, purple);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions. Licence: CC BY-SA 2.5, code examples CC0.
