# Permission elements: Setting the button language

The global [`lang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang) attribute is used by permission elements to select a language for text rendered inside them. This means that you can set a `lang` attribute directly on a permission element or on one of its ancestors to tell the browser what language to use for the button label. If no suitable `lang` attribute is set, the browser's preferred language setting is used.

For example, in a browser set to English, a `<geolocation>` element with no available `lang` attribute will be rendered with a text label along the lines of "Use location".

If we give it a `lang` attribute:

```html
<geolocation lang="de"></geolocation>
```

The text label will change to an equivalent in that language (for example, "Standort verwenden"), provided the browser has a language pack available for that language.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Permission_elements. Licence: CC BY-SA 2.5, code examples CC0.
