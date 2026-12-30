# `view-transition-name` CSS property: Description

By default, when a view transition is applied to a web app, all changes to the UI that occur during that transition are snapshotted and animated together. This is the default — or `root` — snapshot (see [The view transition pseudo-element tree](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using#the_view_transition_pseudo-element_tree)). By default, this animation is a smooth cross-fade, which can be seen in action in the [View Transitions SPA demo](https://mdn.github.io/dom-examples/view-transitions/spa/).

If you want certain elements to be animated differently from the `root` snapshot during the view transition, you can do so by giving them a different `view-transition-name`, for example:

```css
figcaption {
  view-transition-name: figure-caption;
}
```

You can then specify which animations you want for the before and after snapshots using the relevant view transition pseudo-elements — `::view-transition-old()` and `::view-transition-new()`. For example:

```css
::view-transition-old(figure-caption) {
  animation: 0.25s linear both shrink-x;
}

::view-transition-new(figure-caption) {
  animation: 0.25s 0.25s linear both grow-x;
}
```

If you don't want an element to be snapshotted separately, you can specify a `view-transition-name` value of `none`:

```css
.dont-animate-me {
  view-transition-name: none;
}
```

The `view-transition-name` `<custom-ident>` must be unique for each rendered element taking part in the view transition. If two rendered elements have the same `view-transition-name` at the same time, the `ViewTransition.ready` `Promise` will reject and the transition will be skipped.

### Specifying `view-transition-name` values automatically

Sometimes you will want to animate multiple UI elements separately in a view transition. This is often the case when you have a list of elements on a page and want to rearrange them in some way:

```html
<ul>
  <li>Item 1</li>
  <li>Item 2</li>
  <li>Item 3</li>
  <li>Item 4</li>

  <!-- ... -->

  <li>Item 99</li>
</ul>
```

Giving each one a unique name can be inconvenient, especially as the number of elements gets larger:

```css
li:nth-child(1) {
  view-transition-name: item1;
}
li:nth-child(2) {
  view-transition-name: item2;
}
li:nth-child(3) {
  view-transition-name: item3;
}
li:nth-child(4) {
  view-transition-name: item4;
}

/* ... */

li:nth-child(99) {
  view-transition-name: item99;
}
```

To get around this problem, you can use the `match-element` value, which causes the browser to give each selected element a unique internal `view-transition-name`:

```css
li {
  view-transition-name: match-element;
}
```

Because `match-element` assigns automatic `view-transition-name` values based on element identity, it can only be used for same-document view transitions. The auto-generated internal identifiers are not transferrable across different elements or documents.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/view-transition-name. Licence: CC BY-SA 2.5, code examples CC0.
