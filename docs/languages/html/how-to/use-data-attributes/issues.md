# Use data attributes: Issues

Do not store content that should be visible and accessible in data attributes, because assistive technology may not access them. In addition, search crawlers may not index data attributes' values. Often, if you only intend for the data attribute to be displayed, you can directly manipulate [`textContent`](https://developer.mozilla.org/en-US/docs/Web/API/Node/textContent).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/How_to/Use_data_attributes. Licence: CC BY-SA 2.5, code examples CC0.
