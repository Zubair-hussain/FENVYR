# `dir` HTML global attribute: Examples

### Setting document-level direction

Set `dir="rtl"` on the `<html>` element when the page is predominantly written in a right-to-left script, such as Arabic or Hebrew. Use `dir` on a block within the page when that block needs a different base direction.

In this Arabic document, the English paragraph needs both `dir="ltr"` and `lang="en"`.

```html
<!doctype html>
<html dir="rtl" lang="ar">
  <head>
    <meta charset="utf-8" />
    <title>صفحة عربية</title>
  </head>
  <body>
    <p>محتوى الصفحة باللغة العربية.</p>
    <p dir="ltr" lang="en">This paragraph is in English.</p>
  </body>
</html>
```

### Setting text direction explicitly

This example explicitly sets the base direction of two paragraphs. The base direction affects the default alignment and the placement of punctuation.

```html
<p dir="ltr" lang="en">This sentence is in English and reads left to right.</p>
<p dir="rtl" lang="ar">هذه الجملة باللغة العربية وتُقرأ من اليمين إلى اليسار.</p>
```

### Inline bidirectional text

When an inline phrase has a different base direction from the surrounding text, tightly wrap the whole phrase in an element with the appropriate `dir` value. This also isolates the phrase's direction from its surroundings, so punctuation and numbers outside it are not treated as part of the phrase. Use an existing semantic element, such as `<cite>` for a book title, or a `<bdi>` if no other element is appropriate.

```html
<p dir="rtl" lang="ar">
  اقرأ <cite dir="ltr" lang="en">How the Grinch Stole Christmas!</cite> اليوم.
</p>
```

Note that the exclamation mark, a part of the title, is inside the `<cite>` element. If outside, it will adopt the base direction and therefore appear on the left edge of the title.

### Using dir="auto" for user-generated content

When the direction of text is not known in advance, such as for user comments, use `dir="auto"`. The browser uses the first strongly directional character to determine the element's base direction. This is a heuristic, not language detection: a comment that starts with an English name and continues in Arabic will get a left-to-right base direction. Use an explicit direction when it is known.

Here, the paragraphs represent two possible comments. The comments are written by users, so the site is not aware of their languages during rendering.

```html
<p dir="auto">This comment is in English.</p>
<p dir="auto">هذا التعليق باللغة العربية.</p>
```

The `<bdi>` element offers the same effect, and is terser for inline isolation, especially when no semantic element is appropriate.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Global_attributes/dir. Licence: CC BY-SA 2.5, code examples CC0.
