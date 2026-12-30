# `<input type="search">` HTML attribute value

`<input>` elements of type **`search`** are text fields designed for the user to enter search queries into. These are functionally identical to [`text`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/text) inputs, but may be styled differently by the user agent.

```html
<label for="site-search">Search the site:</label>
<input type="search" id="site-search" name="q" />

<button>Search</button>
```

```css
label {
  display: block;
  font:
    1rem "Fira Sans",
    sans-serif;
}

input,
label {
  margin: 0.4rem 0;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/search. Licence: CC BY-SA 2.5, code examples CC0.
