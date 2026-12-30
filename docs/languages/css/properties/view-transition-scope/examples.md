# `view-transition-scope` CSS property: Examples

### Using `view-transition-scope` to isolate snapshots

This example demonstrates how to use `view-transition-scope` to isolate the scope of document-scoped view transitions, enabling the same `view-transition-name` to be used on multiple elements.

#### HTML

The HTML includes a `<button>` element to control updating the DOM, plus several components with the class `change-me`, some of which are nested, all wrapped in a `<section>` element.

```html
<button>Update DOM</button>
<section>
  <div class="change-me"><span>I can change</span></div>
  <div class="change-me">
    <span>I can change</span>
    <div class="change-me"><span>I can change</span></div>
  </div>
  <div class="change-me"><span>I can change</span></div>
</section>
```

#### CSS

We start by setting the same `view-transition-name` on all components. We then set `view-transition-scope: all` on all of them, to isolate the view transition process for each one. Next, we set a longer `animation-duration` on all view transitions with this `view-transition-name` via the `::view-transition-group()` pseudo-element.

```css
body {
  font: 1.2em / 1.5 sans-serif;
  width: 50%;
  max-width: 700px;
  margin: 0 auto;
}

section,
.change-me {
  border: 2px solid #666666;
  padding: 10px;
}

section {
  background-color: orange;
}
```

```css
.change-me {
  background-color: white;
  view-transition-name: para-change;
  view-transition-scope: all;
}

::view-transition-group(para-change) {
  animation-duration: 1s;
}
```

#### JavaScript

The script starts by grabbing references to the button and the `<div>` elements (our components).

```js
const btn = document.querySelector("button");
const divs = document.querySelectorAll("div");
```

Next, we define a function called `updateDivs()`, which toggles the text content of each component's nested `<span>` element between two values, and also toggles the component's foreground and background colors between two values.

```js
function updateDivs() {
  divs.forEach((div) => {
    if (div.firstElementChild.textContent === "I can change") {
      div.firstElementChild.textContent = "I have changed";
      div.style.color = "white";
      div.style.backgroundColor = "black";
    } else {
      div.firstElementChild.textContent = "I can change";
      div.style.color = "black";
      div.style.backgroundColor = "white";
    }
  });
}
```

Finally, we add a `click` event listener to the `<button>` element. When the button is clicked, we first check whether `startViewTransition()` exists on the `document` object — if it does not, we run `updateDivs()` and then `return` out of the function. This first part allows browsers that don't support view transitions to still update the DOM without error. Next, we run `updateDivs()` inside a `startViewTransition()` callback to trigger the view transition as the DOM updates.

```js
btn.addEventListener("click", handleClick);

function handleClick(e) {
  if (!document.startViewTransition) {
    updateDivs();
    return;
  }
  document.startViewTransition(() => {
    updateDivs();
  });
}
```

#### Result

Click the "Update DOM" button to see the view transition. Now try the following:

1. Inspect one of the `<div>` elements.
2. In the Styles panel in your browser's developer tools, uncheck the `view-transition-scope: all;` declaration to disable it.
3. Now switch to the JavaScript Console.
4. Click the "Update DOM" button again.

You should see that the view transition animation is not applied when the DOM changes, and an `InvalidStateError` is reported in the console.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/view-transition-scope. Licence: CC BY-SA 2.5, code examples CC0.
