# Document: writeln() method: Syntax

```js
writeln(markup)
writeln(markup, markup2)
writeln(markup, markup2, /* …, */ markupN)
```

### Parameters

- `markup`, …, `markupN`
  - : `TrustedHTML` or string objects containing the text to be written to the document.

### Return value

None (`undefined`).

### Exceptions

- `InvalidStateError` `DOMException`
  - : The method was called on an XML document, or called when the parser is currently executing a custom element constructor.
- `TypeError`
  - : A string is passed as one of the parameters when [Trusted Types are enforced](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and [no default policy has been defined](https://developer.mozilla.org/en-US/docs/Web/API/TrustedTypePolicyFactory/createPolicy#creating_a_default_policy) for creating `TrustedHTML` objects.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/writeln. Licence: CC BY-SA 2.5, code examples CC0.
