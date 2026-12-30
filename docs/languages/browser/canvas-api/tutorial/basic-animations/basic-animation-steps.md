# Basic animations: Basic animation steps

These are the steps you need to take to draw a frame:

1. **Clear the canvas**
   Unless the shapes you'll be drawing fill the complete canvas (for instance a backdrop image), you need to clear any shapes that have been drawn previously. The easiest way to do this is using the `clearRect()` method.
2. **Save the canvas state**
   If you're changing any setting (such as styles, transformations, etc.) which affect the canvas state and you want to make sure the original state is used each time a frame is drawn, you need to save that original state.
3. **Draw animated shapes**
   The step where you do the actual frame rendering.
4. **Restore the canvas state**
   If you've saved the state, restore it before drawing a new frame.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Canvas_API/Tutorial/Basic_animations. Licence: CC BY-SA 2.5, code examples CC0.
