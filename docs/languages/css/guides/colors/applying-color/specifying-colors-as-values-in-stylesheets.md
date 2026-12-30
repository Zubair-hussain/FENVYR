# Applying color to HTML elements using CSS: Specifying colors as values in stylesheets

Now that you know which [CSS properties let you apply color to elements](#properties_that_can_have_color), you can start adding colors to your websites. Let's look at some examples of using color within a style sheet. In this example, we use several previously mentioned properties, with the concept of applying colors in CSS being the same no matter the property.

Let's look at the result first, before going on to look at the code we need to create it:

### HTML

The HTML responsible for creating the above example is shown here:

```html
<div class="wrapper">
  <div class="boxLeft">
    <p>This is the first box.</p>
  </div>
  <div class="boxRight">
    <p>This is the second box.</p>
  </div>
</div>
```

Here we have a wrapper `<div>` containing two child `<div>`s, each with a single child paragraph (`<p>`). Each content `<div>` is given a different look and feel.

### CSS

Let's look at the CSS that creates the above result a piece at a time.

> [!NOTE]
> We are using multiple [different CSS color value types](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors/Color_values) in this example to demonstrate their use. This is not recommended for production code. When writing CSS, use the most intuitive value type for you and your team.

```css
.wrapper {
  height: 110px;
  padding: 10px;
  display: flex;
  gap: 10px;
  text-align: center;
  font:
    28px "Marker Felt",
    "Zapfino",
    cursive;
  border: 6px solid mediumturquoise;
}

div {
  flex: 1;
}
```

The `.wrapper` class is used to assign styles to the `<div>` that encloses all of our other content. This establishes the height of the container using `height`, allowing the width of this block-level element to default to 100% of its parent. Setting the `display` to `flex` and adding a `10px` `gap` creates a flex container to lay out the children side by side with a gap between all the container's children. We use `flex` to let the flex children grow to fill the container; it doesn't affect the flex container itself.

Of more interest to our discussion here is the use of the `border` property to establish a border around the outside edge of the element. This border is a solid line, 6 pixels wide, in the [named color](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/named-color) `mediumturquoise`.

Within our wrapper, we have a left box and a right box.

```css
.boxLeft {
  background-color: rgb(245 130 130);
  outline: 2px solid darkred;
}
```

The `.boxLeft` class, used to style the box on the left, sets up the color of the background and the outline:

- The box's background color is set by changing the value of the CSS `background-color` property to `rgb(245 130 130)`, using the `rgb()` functional notation.
- An outline is defined for the box. Unlike the more commonly used `border`, `outline` doesn't affect layout at all; it draws over the top of whatever may happen to be outside the element's box instead of making room as `border` does. This outline is a solid, dark red line that's two pixels thick. Note the use of the `darkred` keyword when specifying the color.
- Notice that we're not explicitly setting the text color. That means the value of `color` will be inherited from the nearest containing element that defines it. By default, that's black.

```css
.boxRight {
  background-color: hwb(270deg 63% 13%);
  outline: 4px dashed #6e1478;
  color: hsl(0deg 95% 95%);
  text-decoration-line: underline;
  text-decoration-style: wavy;
  text-decoration-color: #8f8;
  text-decoration: underline wavy #8f8;
  text-shadow: 2px 2px 3px black;
}
```

> [!NOTE]
> We included the `text-decoration-*` styles separately because Safari doesn't support `text-decoration` as a shorthand property.

Finally, the `.boxRight` class sets several styles on the box that's drawn to the right. Then the following colors are established (using five different ways of declaring [color values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors/Color_values)):

- The `background-color` is set using `hwb()` functional notation — `hwb(270deg 63% 13%)`. This is a medium purple color.
- The box's `outline` is used to specify that the box should be enclosed in a four-pixel thick dashed line whose color is a somewhat deeper purple using the six-digit `hex-color` `#6e1478`.
- The foreground (text) color is specified by setting the `color` property using `hsl()` functional notation — `hsl(0deg 95% 95%)`. This is a very light pinkish color.
- We add a green wavy line under the text with the `text-decoration` shorthand, along with the longhand component for browser compatibility. We used the 3-digit `hex-color` `#8f8`, which is the equivalent of `#88ff88`.
- Finally, a bit of a shadow is added to the text using `text-shadow`. Its `color` parameter is set to `black`, a `named-color` value.

We used five different color syntaxes to demonstrate what is possible. In the real world, you and your team will preferably pick a preferred color notation, with everyone working on a code base using the same color syntax.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Colors/Applying_color. Licence: CC BY-SA 2.5, code examples CC0.
