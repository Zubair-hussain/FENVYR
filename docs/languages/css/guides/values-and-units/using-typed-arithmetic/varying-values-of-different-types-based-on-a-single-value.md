# Using CSS typed arithmetic: Varying values of different types based on a single value

The [different type variations](https://mdn.github.io/dom-examples/css-typed-arithmetic/different-type-variations/) example ([see source code](https://github.com/mdn/dom-examples/tree/main/css-typed-arithmetic/different-type-variations)) works in a very similar way to the previous example, except that in this case, we demonstrate the use of a single variable value in the definition of multiple other values with different data types.

Specifically, we set a paragraph's background color _and_ font size based on the viewport width.

### HTML

The markup for this example contains a paragraph of text:

```html
<p>Hello there!</p>
```

### CSS

We start off our CSS in a similar way to the previous demo, creating a unitless value based on the viewport width. This time, we calculate it by dividing `100vw` by `1px` and store the resulting number in a custom property called `--viewport-in-pixels`. The value represents the current viewport width in pixels, without any units.

```css
:root {
  --viewport-in-pixels: calc(100vw / 1px);
}
```

Now on to the styling of the paragraph itself. We first give it some basic styles (a `border` and `text-align` of `center`), then set two values based on the `--viewport-in-pixels` property created earlier:

1. We set the `font-size` of the paragraph to a value equal to `--viewport-in-pixels` divided by `200`, multiplied by `1em` to convert the numeric quotient into `em`s.
2. We set the `background-color` of the paragraph to an [`lch()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/lch) color value. The lightness and chroma components are constant values (`75%` and `50%`, respectively), whereas the hue component is set to `--viewport-in-pixels` divided by `10`, plus `100`. We then multiply the result of that by `1deg` to ensure the value is an `angle`.
   > [!NOTE]
   > This last step is not strictly necessary, as `lch()` also accepts unitless hue values. However, a degree value may be more intuitive, and we wanted to show another example of how the unitless value can be converted into a different data type.

```css
p {
  border: 5px solid black;
  text-align: center;
  font-size: calc(1em * (var(--viewport-in-pixels) / 200));
  background-color: lch(
    75% 50% calc((100 + (var(--viewport-in-pixels) / 10)) * 1deg)
  );
}
```

### Result

To see the result, [view our different type variations example live](https://mdn.github.io/dom-examples/css-typed-arithmetic/different-type-variations/) ([see source code](https://github.com/mdn/dom-examples/tree/main/css-typed-arithmetic/different-type-variations)). Try altering the viewport width to see how the paragraph font size and background color both vary as a result.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic. Licence: CC BY-SA 2.5, code examples CC0.
