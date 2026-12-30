# `overscroll-behavior` CSS property: Description

By default, mobile browsers tend to provide a "bounce" effect or even a page refresh when the top or bottom of a page (or other scroll area) is reached. You may also have noticed that when you have a dialog box with scrolling content at the top of a page that also has scrolling content, once the dialog box's scroll boundary is reached, the underlying page will then start to scroll — this is called scroll chaining.

In some cases, these behaviors are not desirable. You can use `overscroll-behavior` to get rid of unwanted scroll chaining and the browser's "pull to refresh"-type behavior.

Note that this property applies only to scroll containers. In particular, since an [`<iframe>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe) is not a scroll container, setting this property on an iframe has no effect. To control scroll chaining from an iframe, set `overscroll-behavior` on both the [`<html>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/html) and the [`<body>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/body) elements of the iframe's document.

A scroll container that has no scrollable overflow, such as an element with `overflow: hidden`, is always considered to be at its scroll boundary. So setting a non-default `overscroll-behavior` such as `contain` or `none` on it will prevent scroll chaining to ancestor scroll containers. This can be used to prevent background scrolling while a dialog or overlay is open.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/overscroll-behavior. Licence: CC BY-SA 2.5, code examples CC0.
