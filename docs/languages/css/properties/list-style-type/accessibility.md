# `list-style-type` CSS property: Accessibility

Safari will not recognize an ordered or unordered list as a list in the accessibility tree if it has a `list-style-type` value of `none`. This can be resolved by adding `role="list"` to the list's opening tag. To learn more about this and potential workarounds, see [`list-style`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/list-style#accessibility).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/list-style-type. Licence: CC BY-SA 2.5, code examples CC0.
