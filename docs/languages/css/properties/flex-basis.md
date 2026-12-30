# `flex-basis` CSS property

The **`flex-basis`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the initial main size of a flex item. It sets the size of the content box unless otherwise set with `box-sizing`.

> [!NOTE]
> It is recommended to use the `flex` shorthand with a keyword value like `auto` or `initial` instead of setting `flex-basis` on its own. The [keyword values](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/flex#values) expand to reliable combinations of `flex-grow`, `flex-shrink`, and `flex-basis`, which help to achieve the commonly desired flex behaviors.

```css
flex-basis: auto;
```

```css
flex-basis: 0;
```

```css
flex-basis: 200px;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">Item One</div>
  <div>Item Two</div>
  <div>Item Three</div>
</section>
```

```css
.default-example {
  border: 1px solid #c5c5c5;
  width: auto;
  max-height: 300px;
  display: flex;
}

.default-example > div {
  background-color: rgb(0 0 255 / 0.2);
  border: 3px solid blue;
  margin: 10px;
  flex-grow: 1;
  flex-shrink: 1;
  flex-basis: auto;
}
```

In this example, the `flex-grow` and `flex-shrink` properties are both set to `1` on all three items, indicating that the flex item can grow and shrink from the initial `flex-basis`.

The demo changes the `flex-basis` value set on the first flex item, causing it to grow or shrink to fill the available space. The other flex items will also change size; they will be at least `min-content`-sized. For example, when the `flex-basis` of the first item is set to `200px`, it will start at `200px` but then shrink to fit the space available.

If `flex-basis` is set to a value other than `auto` and there is a `width` (or `height` in case of `flex-direction: column`) set for that same flex item, the `flex-basis` value takes precedence.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/flex-basis. Licence: CC BY-SA 2.5, code examples CC0.
