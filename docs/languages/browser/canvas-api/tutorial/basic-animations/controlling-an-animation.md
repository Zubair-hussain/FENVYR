# Basic animations: Controlling an animation

Shapes are drawn to the canvas by using the canvas methods directly or by calling custom functions. In normal circumstances, we only see these results appear on the canvas when the script finishes executing. For instance, it isn't possible to do an animation from within a `for` loop.

That means we need a way to execute our drawing functions over a period of time. There are two ways to control an animation like this.

### Scheduled updates

First there's the `setInterval()`, `setTimeout()`, and `requestAnimationFrame()` functions, which can be used to call a specific function over a set period of time.

- `setInterval()`
  - : Starts repeatedly executing the function specified by `function` every `delay` milliseconds.
- `setTimeout()`
  - : Executes the function specified by `function` in `delay` milliseconds.
- `requestAnimationFrame()`
  - : Tells the browser that you wish to perform an animation and requests that the browser call a specified function to update an animation before the next repaint.

If you don't want any user interaction you can use the `setInterval()` function, which repeatedly executes the supplied code. If we wanted to make a game, we could use keyboard or mouse events to control the animation and use `setTimeout()`. By setting listeners using `addEventListener()`, we catch any user interaction and execute our animation functions.

> [!NOTE]
> In the examples below, we'll use the `Window.requestAnimationFrame()` method to control the animation. The `requestAnimationFrame` method provides a smoother and more efficient way for animating by calling the animation frame when the system is ready to paint the frame. The number of callbacks is usually 60 times per second and may be reduced to a lower rate when running in background tabs. For more information about the animation loop, especially for games, see the article [Anatomy of a video game](https://developer.mozilla.org/en-US/docs/Games/Anatomy) in our [Game development zone](https://developer.mozilla.org/en-US/docs/Games).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Canvas_API/Tutorial/Basic_animations. Licence: CC BY-SA 2.5, code examples CC0.
