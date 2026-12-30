# `flex-wrap` CSS property

The **`flex-wrap`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets whether flex items are forced onto one line or can wrap onto multiple lines. If wrapping is allowed, it sets the direction that lines are stacked.

The `flex-flow` property shorthand can be used to set both the `flex-direction` and `flex-wrap` properties, which define the flex container's main and cross axes, respectively.

```css
flex-wrap: nowrap;
```

```css
flex-wrap: wrap;
```

```css
flex-wrap: wrap-reverse;
```

```css
flex-wrap: wrap balance;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    <div>Item One</div>
    <div>Item Two</div>
    <div>Item Three</div>
    <div>Item Four</div>
    <div>Item Five</div>
    <div>Item Six</div>
    <div>Item Seven</div>
  </div>
</section>
```

```css
#example-element {
  border: 1px solid #c5c5c5;
  width: 80%;
  display: flex;
}

#example-element > div {
  background-color: rgb(0 0 255 / 0.2);
  border: 3px solid blue;
  width: 60px;
  margin: 10px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/flex-wrap. Licence: CC BY-SA 2.5, code examples CC0.
