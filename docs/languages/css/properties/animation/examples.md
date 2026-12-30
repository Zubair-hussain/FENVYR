# `animation` CSS property: Examples

> [!NOTE]
> Animating [CSS box model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model) properties is discouraged as it leads to layout reflow and repaints. Animating any box model property is inherently CPU-intensive; consider animating the [transform](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transform) property instead.

### Basic usage: a sunrise

In this example, we demonstrate basic usage of the `animation` shorthand by animating a yellow sun across a light blue sky. The sun rises to the center of the viewport and then falls out of sight.

#### HTML

We include a single `<div>` element to represent our sun.

```html
<div class="sun"></div>
```

#### CSS

We start by creating the sun and the sky. The sky is the `:root` of the HTML document. We hide any content that is outside the viewport, which in our case will be any part of the sun below the horizon, by setting the `overflow` to hidden. We also use the `justify-content` property to center the sun in the background. We make the sun yellow, declare its `height` to be the height of the viewport (`100vh`), and set its width to equal its height by setting the `aspect-ratio` to `1`. We turn the square `<div>` into a circle using the `border-radius` property.

```css
:root {
  overflow: hidden;
  background-color: lightblue;
  display: flex;
  justify-content: center;
}

.sun {
  background-color: yellow;
  border-radius: 50%;
  height: 100vh;
  aspect-ratio: 1;
  animation: 4s linear 0s infinite alternate sunrise;
}
```

Next, we define some animation `@keyframes` that will push the element on which they are applied down past the viewport and then return the element to its default position using [CSS transforms](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transforms):

```css
@keyframes sunrise {
  from {
    transform: translateY(110vh);
  }
  to {
    transform: translateY(0);
  }
}
```

The last step is to apply the animation! We use the `animation` shorthand property to apply the `sunrise` keyframe animation to the `.sun` `<div>`. The animation is set to play for infinite iterations, with each one lasting 4 seconds; the animation direction alternates with each iteration:

```css
.sun {
  animation: 4s linear 0s infinite alternate sunrise;
}
```

#### Results

### Applying multiple animations

This example demonstrates applying multiple animations to a single element. Expanding on the previous example, with a sun that rises and falls on a light blue background, here we will gradually rotate the sun through a rainbow of colors. The timing of the sun's position and color are independent.

```html
<div class="sun"></div>
```

```css
:root {
  overflow: hidden;
  background-color: lightblue;
  display: flex;
  justify-content: center;
}

.sun {
  background-color: yellow;
  border-radius: 50%;
  height: 100vh;
  aspect-ratio: 1 / 1;
}

@keyframes sunrise {
  from {
    transform: translateY(110vh);
  }
  to {
    transform: translateY(0);
  }
}
```

We include the same HTML and CSS as in the previous example, and add a second set of animation `@keyframes` to apply a `filter` that rotates the hue through all possible values using the [`hue-rotate()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/filter-function/hue-rotate) filter function:

```css
@keyframes psychedelic {
  from {
    filter: hue-rotate(0deg);
  }
  to {
    filter: hue-rotate(360deg);
  }
}
```

We then apply the two animations to our sun. Multiple animations are separated by commas, and each animation's parameters are set independently:

```css
.sun {
  animation:
    4s linear 0s infinite alternate sunrise,
    24s linear 0s infinite psychedelic;
}
```

#### Results

### Cascading multiple animations

This example demonstrates what happens when multiple animations define values for the same property. This example expands upon the [basic usage](#basic_usage_a_sunrise) example, with two animations applied that both set a `transform` value.

```html
<div class="sun"></div>
```

```css
:root {
  overflow: hidden;
  background-color: lightblue;
  display: flex;
  justify-content: center;
}

.sun {
  background-color: yellow;
  border-radius: 50%;
  height: 100vh;
  aspect-ratio: 1 / 1;
}
```

We use the same HTML and CSS as in the first example, including the original `sunrise` animation, and a second animation named `bounce`. The two animations declare values for the same property:

```css
@keyframes sunrise {
  from {
    transform: translateY(110vh);
  }
  to {
    transform: translateY(0);
  }
}

@keyframes bounce {
  from {
    transform: translateX(-50vw);
  }
  to {
    transform: translateX(50vw);
  }
}
```

We apply both animations to the sun. When two animations apply different values to the same property, animations declared later in the cascade override previously-declared animations. In this case, the `transform` value on the `bounce` animation "wins" the [cascade](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#css_animations_and_the_cascade), and overrides the transform set by `sunrise`, so the sun will only move horizontally.

```css
.sun {
  animation:
    4s linear 0s infinite alternate sunrise,
    4s linear 0s infinite alternate bounce;
}
```

#### Results

The sun bounces between the
left- and right-hand sides of the viewport. The sun remains in the viewport even
though the `sunrise` animation is defined. The `sunrise` animation's transform property
is overridden by the bounce animation.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation. Licence: CC BY-SA 2.5, code examples CC0.
