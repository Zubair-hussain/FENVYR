# Using environment variables: Using environment variables with env() example

We can use environment variables to ensure that a fixed app toolbar is not obscured by notifications appearing at the bottom of the device. In devices that display notifications at the bottom of the screen, the user agent will set the value of the `safe-area-inset-bottom` environment variable to be the distance from the top of what is blocking the viewport to the bottom of the viewport; in our example, this is likely the height of any visible notifications. On a rectangular desktop monitor, the `safe-area-inset-bottom` is generally `0`. We will use this value to create space at the bottom of the viewport for the notification to display without obscuring the content.

Our `<body>` has two children; the `<main>` contains our entire application other than the `<footer>` toolbar.

```html
<body>
  <main>Application</main>
  <footer>Toolbar</footer>
</body>
```

The `<body>` is defined as a flex container that fills the height of the viewport. The `<main>` application is allowed to grow to fill any space not occupied by its sibling `<footer>`.

```css
body {
  display: flex;
  flex-flow: column nowrap;
  height: 100vh;
}

main {
  flex: 1;
  padding: 1em;
  overflow-y: auto;
}
```

The `<footer>` is positioned to be stuck to the bottom of the viewport. The declaration [`position: sticky`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/position#sticky) offsets the element relative to the `<body>` (its scrolling ancestor and [containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block)), based on the `bottom` value of `0`. We give the `<footer>` a `padding` value of `1em` on all four sides. We then add the `safe-area-inset-bottom` value to the `1em` of bottom padding, with a fallback of `1em`.

```css
footer {
  position: sticky;
  bottom: 0;
  padding: 1em;
  padding-bottom: calc(1em + env(safe-area-inset-bottom, 1em));
}
```

Additional CSS is hidden for brevity.

```css
main {
  background-color: palegoldenrod;
}
footer {
  background-color: black;
  color: white;
  border-top: 1px solid white;
  display: flex;
  justify-content: space-between;
}

footer::before,
footer::after {
  content: "Button" / "Fake button";
  padding: 3px 0.5em;
  background: white;
  color: black;
  border-radius: 3px;
}
```

The bottom padding of the footer will extend beyond `1em` on devices that have the `safe-area-inset-bottom` environment variable with a value greater than `0`. This CSS provides extra padding to grow the footer as needed, be it because of notifications, a device notch in the screen, or because the device doesn't have square corners.

In the future, we may see support for developer-defined environment variables, but this has not yet been defined or implemented.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Environment_variables/Using. Licence: CC BY-SA 2.5, code examples CC0.
