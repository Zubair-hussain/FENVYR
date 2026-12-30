# `letter-spacing` CSS property: Internationalization concerns

Some written languages should not have any letter spacing applied. For instance, languages that use the Arabic script expect connected letters to remain visually connected, as in the following example. Applying letter spacing may lead to the text looking broken.

```html
<p lang="ar" dir="rtl">شسيبتنمك</p>
```

```css
p {
  font-size: 3em;
  margin-inline-start: 5px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/letter-spacing. Licence: CC BY-SA 2.5, code examples CC0.
