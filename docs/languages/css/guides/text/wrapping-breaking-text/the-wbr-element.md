# Wrapping and breaking text: The <wbr> element

If you know where you want a long string to be allowed to break, you can also use the HTML `<wbr>` element. The `<wbr>` element introduces a line break opportunity—if the word overflows, it will wrap at this position. This allows you to preserve meaningful segments in the string, such as long URLs.

In the example below, the browser may break the text at the location of the `<wbr>`.

```html
<div class="box">
  Llanfair<wbr />pwllgwyngyll<wbr />gogerychwyrndrobwllllantysiliogogogoch
</div>
```

```css
.box {
  border: 4px solid #f76707;
  border-radius: 5px;
  padding: 10px;
  inline-size: 150px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Text/Wrapping_breaking_text. Licence: CC BY-SA 2.5, code examples CC0.
