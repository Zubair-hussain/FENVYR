# Element: className property

The **`className`** property of the `Element` interface reflects the element's [`class`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/class) content attribute.

## Value

A string representing the class or space-separated classes of the current element.

## Examples

```js
const el = document.getElementById("item");
el.className = el.className === "active" ? "inactive" : "active";
```

## Notes

The name `className` is used for this property instead of `class`
because of conflicts with the "class" keyword in many languages which are used to
manipulate the DOM.

`className` can also be an instance of `SVGAnimatedString` if
the `element` is an `SVGElement`. It is easier to get/set the
`class` attribute of an element using `Element.getAttribute` and
`Element.setAttribute` if you are dealing with SVG elements. However, take
into account that `Element.getAttribute` returns
[`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null)
instead of `""` if the `element` has an empty [`class` attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/class).

```js
elm.setAttribute("class", "my-class");
const myClass = elm.getAttribute("class");
```

> [!NOTE]
> `class` is the name of an **HTML Attribute**, while
> `className` is the name of a **DOM Property**.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/className. Licence: CC BY-SA 2.5, code examples CC0.
