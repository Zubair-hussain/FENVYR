# `:volume-locked` CSS pseudo-class

The **`:volume-locked`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-class](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-classes) selector represents an element that is capable of making sound, such as `<audio>` or `<video>`, but the audio volume of the media element is currently "locked" by the user.

User agents may set media [`muted`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/muted) or [`volume`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/volume) values according to user preferences (e.g., remembering the last set value across sessions, on a per-site basis, or otherwise).
An element that is `:volume-locked` cannot be muted, un-muted, or have its volume changed via JavaScript. The locked status is an operating system or user agent preference.

## Syntax

```css
:volume-locked {
  /* ... */
}
```

## Examples

### CSS

```css
:volume-locked {
  border: 5px solid green;
}

video:volume-locked {
  border: 5px solid aqua;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:volume-locked. Licence: CC BY-SA 2.5, code examples CC0.
