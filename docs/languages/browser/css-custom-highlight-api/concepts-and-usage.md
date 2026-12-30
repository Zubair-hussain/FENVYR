# CSS Custom Highlight API: Concepts and usage

Styling text ranges on a webpage can be very useful. For example, text editing web apps highlight spelling or grammar errors, and code editors highlight syntax errors.

The CSS Custom Highlight API extends the concept of other highlight pseudo-elements such as `::selection`, `::spelling-error`, `::grammar-error`, and `::target-text` by providing a way to create and style arbitrary `StaticRange` or `Range` objects, rather than being limited to browser-defined ranges.

Using the CSS Custom Highlight API, you can programmatically create text ranges and highlight them without affecting the DOM structure in the page.

There are four steps to style text ranges on a webpage using the CSS Custom Highlight API:

1. Creating `StaticRange` or `Range` objects.
2. Creating `Highlight` objects for these ranges.
3. Registering the highlights using the `HighlightRegistry`.
4. Styling the highlights using the `::highlight()` pseudo-element.

### Create ranges

The first step is to create `StaticRange` or `Range` objects for the text ranges that you want to style.

Use `StaticRange` objects if the DOM won't change while the highlight is displayed or if your code watches for DOM changes and recreates the ranges after each change. A `StaticRange` isn't updated when the DOM changes. After a change, it might cover the wrong text or no longer be [valid](https://developer.mozilla.org/en-US/docs/Web/API/StaticRange#description), and the highlight ignores ranges that aren't valid.

Use `Range` objects if you want the browser to keep the ranges matched to the content as the DOM changes. This is convenient, but updating ranges on every DOM change has a significant performance cost.

To create `StaticRange` objects, pass an object with `startContainer`, `startOffset`, `endContainer`, and `endOffset` properties to the `StaticRange()` constructor. This example and the next one create two ranges in the text of an element with the ID `foo`. The element must start with at least 60 characters of text:

```js
const textNode = document.getElementById("foo").firstChild;

const range1 = new StaticRange({
  startContainer: textNode,
  startOffset: 10,
  endContainer: textNode,
  endOffset: 20,
});

const range2 = new StaticRange({
  startContainer: textNode,
  startOffset: 40,
  endContainer: textNode,
  endOffset: 60,
});
```

If the DOM might change while the highlight is displayed, watch for changes (for example, with a `MutationObserver`), and after each change, remove the stale static ranges from the highlight and add new ones that match the updated content.

To create `Range` objects instead:

```js
const textNode = document.getElementById("foo").firstChild;

const range1 = new Range();
range1.setStart(textNode, 10);
range1.setEnd(textNode, 20);

const range2 = new Range();
range2.setStart(textNode, 40);
range2.setEnd(textNode, 60);
```

### Create highlights

The second step is to instantiate `Highlight` objects for your text ranges.

Multiple ranges can be associated to one highlight. If you want to highlight multiple pieces of text the same way, you need to create a single highlight and initialize it with the corresponding ranges.

```js
const highlight = new Highlight(range1, range2);
```

But you can also create as many highlights as you need. For example, if you are building a collaborative text editor where each user gets a different text color, then you can create one highlight per user, as seen in the code snippet below:

```js
const user1Highlight = new Highlight(user1Range1, user1Range2);
const user2Highlight = new Highlight(user2Range1, user2Range2, user2Range3);
```

Each highlight can be styled differently.

### Register highlights

Once highlights have been created, register them by using the `HighlightRegistry` available as `CSS.highlights`.

The registry is a `Map`-like object used to register highlights by names, as seen below:

```js
CSS.highlights.set("user-1-highlight", user1Highlight);
CSS.highlights.set("user-2-highlight", user2Highlight);
```

In the above code snippet, the `user-1-highlight` and `user-2-highlight` strings are custom identifiers that can be used in CSS to apply styles to the registered highlights.

You can register as many highlights as you need in the registry, as well as remove highlights and clear the entire registry.

```js
// Remove a single highlight from the registry.
CSS.highlights.delete("user-1-highlight");

// Clear the registry.
CSS.highlights.clear();
```

### Style highlights

The final step is to style the registered highlights. This is done by using the `::highlight()` pseudo-element. For example, to style the `user-1-highlight` highlight registered in the previous step:

```css
::highlight(user-1-highlight) {
  background-color: yellow;
  color: black;
}
```

### Accessibility

The custom highlights do not inherently provide semantic meaning in the document structure. The `type` attribute exposes semantics (such as spelling or grammar errors) to assistive technologies, but support may vary across platforms and the type used.

If compatibility with assistive technologies is a concern, consider using semantic HTML elements such as `<mark>` or providing additional accessible cues for highlights that communicate important information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSS_Custom_Highlight_API. Licence: CC BY-SA 2.5, code examples CC0.
