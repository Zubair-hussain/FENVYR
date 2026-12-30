# Basic usage of canvas: A skeleton template

Here is a minimalistic template, which we'll be using as a starting point for later examples.

> [!NOTE]
> It is not good practice to embed a script inside HTML. We do it here to keep the example concise.

```html
<!doctype html>
<html lang="en-US">
  <head>
    <meta charset="utf-8" />
    <title>Canvas tutorial</title>
    <style>
      canvas {
        border: 1px solid black;
      }
    </style>
  </head>
  <body>
    <canvas id="canvas" width="150" height="150"></canvas>
    <script>
      function draw() {
        const canvas = document.getElementById("canvas");
        const ctx = canvas.getContext("2d");
      }
      draw();
    </script>
  </body>
</html>
```

The script includes a function called `draw()`, which is executed once the page finishes loading; this is done by putting the script after the main body content. This function, or one like it, could also be called using `setTimeout()`, `setInterval()`, or the `load` event handler, as long as the page has been loaded first.

At this point, this document should be rendered blank.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Canvas_API/Tutorial/Basic_usage. Licence: CC BY-SA 2.5, code examples CC0.
