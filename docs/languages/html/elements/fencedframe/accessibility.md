# `<fencedframe>` HTML fenced frame element: Accessibility

People navigating with assistive technology, such as a screen reader, can use the [`title` attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/title) on a `<fencedframe>` to label its content. The title's value should concisely describe the embedded content:

```html
<fencedframe
  title="Advertisement for new Log. From Blammo!"
  width="640"
  height="320"></fencedframe>
```

Without this title, they have to navigate into the `<fencedframe>` to determine what its embedded content is. This context shift can be confusing and time-consuming, especially for pages with multiple `<fencedframe>`s and/or if embeds contain interactive content like video or audio.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/fencedframe. Licence: CC BY-SA 2.5, code examples CC0.
