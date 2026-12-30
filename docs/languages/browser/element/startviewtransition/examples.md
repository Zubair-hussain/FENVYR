# Element: startViewTransition() method: Examples

See [Using element-scoped view transitions](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using_element-scoped) for more examples.

### Animating a slideshow

This is a basic example of using an element-scoped view transition to smoothly animate the DOM changes to a slideshow when a button is clicked.

#### HTML

The HTML includes a `<section>` element to represent the slideshow, a `<button>` to press to change the slide content, and some surrounding `<p>` content.

```html
<p>
  Lorem ipsum dolor sit amet, consectetur adipisicing elit. Donec a diam lectus.
  Set sit amet ipsum mauris.
</p>
<section>Slide 1</section>
<button>Update slide</button>
<p>
  Maecenas congue ligula as quam viverra nec consectetur ant hendrerit. Donec et
  mollis dolor.
</p>
```

#### CSS

The CSS uses [flexbox](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/CSS_layout/Flexbox) to center the slide's content and sets the `animation-duration` of the view transition to `1s` via the `::view-transition-group` pseudo-element.

```css
html {
  font-family: sans-serif;
}
section {
  height: 200px;
  font-size: 2rem;
  background-color: green;
}
button {
  position: absolute;
  top: 5px;
  right: 5px;
}
```

```css
section {
  display: flex;
  justify-content: center;
  align-items: center;
}
::view-transition-group(root) {
  animation-duration: 1s;
}
```

#### JavaScript

The script starts by grabbing references to the `<section>` and `<button>` elements and adding a `click` event listener to the button.

```js
const slide = document.querySelector("section");
const btn = document.querySelector("button");
btn.addEventListener("click", handleClick);
```

Next, we define a function called `updateSlide()`, which toggles the content and background color of the slide between two sets of values.

```js
function updateSlide() {
  if (slide.textContent === "Slide 1") {
    slide.textContent = "Slide 2";
    slide.style.backgroundColor = "orange";
  } else {
    slide.textContent = "Slide 1";
    slide.style.backgroundColor = "green";
  }
}
```

Finally, we define the event handler function, `handleClick()`. When the button is clicked, we first check whether `Element.startViewTransition()` exists, and if not, just run the `updateSlide()` function and `return`. This ensures that the update will still work in non-supporting browsers, albeit without the animation. If `Element.startViewTransition()` is supported, we call it on the `<section>` element, and call `updateSlide()` inside its callback.

```js
function handleClick() {
  if (!slide.startViewTransition) {
    updateSlide();
    return;
  }

  const transition = slide.startViewTransition(() => {
    updateSlide();
  });
}
```

#### Result

Click the "Update slide" button to update the slide element DOM and see the view transition.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/startViewTransition. Licence: CC BY-SA 2.5, code examples CC0.
