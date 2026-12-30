# `<big>` HTML bigger text element

The **`<big>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) deprecated element renders the enclosed text at a font size one level larger than the surrounding text (`medium` becomes `large`, for example). The size is capped at the browser's maximum permitted font size.

> [!WARNING]
> This element has been removed from the specification and shouldn't be used anymore. Use the CSS `font-size` property to adjust the font size.

## Attributes

This element has no other attributes than the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes), common to all elements.

## Examples

Here we see examples showing the use of `<big>` followed by an example showing how to accomplish the same results using modern CSS syntax instead.

### Using big

This example uses the obsolete `<big>` element to increase the size of some text.

#### HTML

```html
<p>
  This is the first sentence.
  <big>This whole sentence is in bigger letters.</big>
</p>
```

#### Result

### Using CSS `font-size`

This example uses the CSS `font-size` property to increase the font size by one level.

#### HTML

```html
<p>
  This is the first sentence.
  <span class="bigger">This whole sentence is in bigger letters.</span>
</p>
```

#### CSS

```css
.bigger {
  font-size: larger;
}
```

#### Result

## DOM interface

This element implements the `HTMLElement` interface.

<!-- ## Technical summary -->

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/big. Licence: CC BY-SA 2.5, code examples CC0.
