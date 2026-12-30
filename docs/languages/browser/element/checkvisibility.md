# Element: checkVisibility() method

The **`checkVisibility()`** method of the `Element` interface checks whether the element is potentially visible.

The method returns `false` in either of the following situations:

- The element doesn't have an associated box, for example because the CSS `display` property is set to [`none`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/display#none) or [`contents`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/display#contents).
- The element is not being rendered because the element or an ancestor element sets the `content-visibility` property to [`hidden`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content-visibility#hidden).

The optional parameter enables additional checks to test for other interpretations of what "visible" means.
For example, you can further check whether an element has an opacity of `0`, if the value of the element `visibility` property makes it invisible, or if the element `content-visibility` property has a value of [`auto`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content-visibility#auto) and its rendering is currently being skipped.

Note that a return value of `true` does not guarantee the element is visible to the user, just that it may be visible.
Elements outside the viewport or occluded by other content may still return `true`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/checkVisibility. Licence: CC BY-SA 2.5, code examples CC0.
