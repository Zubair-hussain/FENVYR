# HTMLTemplateElement

The **`HTMLTemplateElement`** interface enables access to the contents of an HTML `<template>` element.

> [!NOTE]
> An HTML parser can create either an `HTMLTemplateElement` or a `ShadowRoot` when it parses a `<template>` element, depending on the `<template>` attributes.
> If an `HTMLTemplateElement` is created the "shadow" attributes are reflected from the template.
> However these are not useful, because an `HTMLTemplateElement` is not a shadow root and cannot subsequently be changed to a shadow root.

## Instance properties

_This interface inherits the properties of `HTMLElement`._

- `content` (read-only)
  - : A read-only `DocumentFragment` which contains the DOM subtree representing the `<template>` element's template contents.
- `htmlFor` (experimental)
  - : A string reflecting the [`for`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#for) HTML attribute, containing the ID of the Processing Instruction marker to replace with the contents of this `<template>` element.
- `shadowRootMode`
  - : A string that reflects the value of the [`shadowrootmode`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#shadowrootmode) attribute of the associated `<template>` element.
- `shadowRootDelegatesFocus`
  - : A boolean that reflects the value of the [`shadowrootdelegatesfocus`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#shadowrootdelegatesfocus) attribute of the associated `<template>` element.
- `shadowRootClonable`
  - : A boolean that reflects the value of the [`shadowrootclonable`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#shadowrootclonable) attribute of the associated `<template>` element.
- `shadowRootCustomElementRegistry`
  - : A string that reflects the value of the [`shadowrootcustomelementregistry`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#shadowrootcustomelementregistry) attribute of the associated `<template>` element, indicating that the declarative shadow root will use a scoped `CustomElementRegistry`.
- `shadowRootSerializable`
  - : A boolean that reflects the value of the [`shadowrootserializable`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#shadowrootserializable) attribute of the associated `<template>` element.
- `shadowRootSlotAssignment`
  - : A string that reflects the value of the [`shadowrootslotassignment`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#shadowrootslotassignment) attribute of the associated `<template>` element.

## Instance methods

_This interface inherits the methods of `HTMLElement`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLTemplateElement. Licence: CC BY-SA 2.5, code examples CC0.
