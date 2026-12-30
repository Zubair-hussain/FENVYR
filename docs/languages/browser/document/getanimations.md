# Document: getAnimations() method

The `getAnimations()` method of the `Document` interface
returns an array of all `Animation` objects currently in effect whose
target elements are descendants of the document. This array includes [CSS Animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations), [CSS Transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions), and [Web Animations](https://developer.mozilla.org/en-US/docs/Web/API/Web_Animations_API).

## Syntax

```js
getAnimations()
```

### Parameters

None.

### Return value

An `Array` of `Animation` objects, each representing one
animation currently associated with elements which are descendants of the
`Document` on which it's called.

## Examples

The following code snippet will slow down all animations on a page by halving their
`Animation.playbackRate`.

```js
document.getAnimations().forEach((animation) => {
  animation.playbackRate *= 0.5;
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/getAnimations. Licence: CC BY-SA 2.5, code examples CC0.
