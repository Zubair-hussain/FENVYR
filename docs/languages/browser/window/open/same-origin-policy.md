# Window: open() method: Same-origin policy

If the newly opened browsing context does not share the same [origin](https://developer.mozilla.org/en-US/docs/Glossary/Origin), the opening script will not be able to interact (reading or writing) with the browsing context's content.

```js
// Script from example.com
const otherOriginContext = window.open("https://example.org");
// example.com and example.org are not the same origin

console.log(otherOriginContext.origin);
// DOMException: Permission denied to access property "origin" on cross-origin object
```

```js
// Script from example.com
const sameOriginContext = window.open("https://example.com");
// This time, the new browsing context has the same origin

console.log(sameOriginContext.origin);
// https://example.com
```

For more information, refer to the [Same-origin policy](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy) article.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/open. Licence: CC BY-SA 2.5, code examples CC0.
