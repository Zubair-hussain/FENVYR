# Using CSS gradients: Using linear gradients

A linear gradient creates a band of colors that progress in a straight line.

### A basic linear gradient

To create the most basic type of gradient, all you need is to specify two colors. These are called _color stops_. You must have at least two, but you can have as many as you want.

```html
<div class="simple-linear"></div>
```

```css
div {
  width: 120px;
  height: 120px;
}
```

```css
.simple-linear {
  background: linear-gradient(blue, pink);
}
```

### Changing the direction

By default, linear gradients run from top to bottom. You can change their rotation by specifying a direction.

```html
<div class="horizontal-gradient"></div>
```

```css
div {
  width: 120px;
  height: 120px;
}
```

```css
.horizontal-gradient {
  background: linear-gradient(to right, blue, pink);
}
```

### Diagonal gradients

You can even make the gradient run diagonally, from corner to corner.

```html
<div class="diagonal-gradient"></div>
```

```css
div {
  width: 200px;
  height: 100px;
}
```

```css
.diagonal-gradient {
  background: linear-gradient(to bottom right, blue, pink);
}
```

### Using angles

If you want more control over its direction, you can give the gradient a specific angle.

```html
<div class="angled-gradient"></div>
```

```css
div {
  width: 120px;
  height: 120px;
}
```

```css
.angled-gradient {
  background: linear-gradient(70deg, blue, pink);
}
```

When using an angle, `0deg` creates a vertical gradient running bottom to top, `90deg` creates a horizontal gradient running left to right, and so on in a clockwise direction. Negative angles run in the counterclockwise direction.

![Four boxes listing angle and showing associated gradient from red to white. 0deg starts at the bottom and goes up. 90deg starts at left and goes right. 180deg starts at the top and goes down. -90deg starts at right and goes left.](linear_red_angles.png)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Images/Using_gradients. Licence: CC BY-SA 2.5, code examples CC0.
