# `transition-timing-function` CSS property

The **`transition-timing-function`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets how intermediate values are calculated for CSS properties being affected by a [transition effect](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions/Using).

```css
transition-timing-function: linear;
```

```css
transition-timing-function: ease-in;
```

```css
transition-timing-function: steps(6, end);
```

```css
transition-timing-function: cubic-bezier(0.29, 1.01, 1, -0.68);
```

```html
<section id="default-example">
  <div id="example-element">Hover to see<br />the transition.</div>
</section>
```

```css
#example-element {
  background-color: #e4f0f5;
  color: black;
  padding: 1rem;
  border-radius: 0.5rem;
  font: 1em monospace;
  width: 100%;
  transition: margin-right 2s;
}

#default-example:hover > #example-element {
  background-color: #990099;
  color: white;
  margin-right: 40%;
}
```

This, in essence, lets you establish an acceleration curve so that the speed of the transition can vary over its duration.

This acceleration curve is defined using one `easing-function` for each property to be transitioned.

You may specify multiple easing functions; each one will be applied to the corresponding property as specified by the `transition-property` property, which acts as a `transition-property` list. If there are fewer easing functions specified than in the `transition-property` list, the user agent must calculate which value is used by repeating the list of values until there is one for each transition property. If there are more easing functions, the list is truncated to the right size. In both cases, the CSS declaration stays valid.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/transition-timing-function. Licence: CC BY-SA 2.5, code examples CC0.
