# `<template>` HTML content template element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `for` (experimental)
  - : The `for` attribute is used for out-of-order patching with `<template for="...">`, matching an equivalent `<?start id="...">` or `<?marker "...">` marker. See the [out-of-order patching section](#out-of-order_patching) and [examples section](#examples).

- `shadowrootmode`
  - : Creates a [shadow root](https://developer.mozilla.org/en-US/docs/Glossary/Shadow_tree) for the parent element.
    It is a declarative version of the `Element.attachShadow()` method and accepts the same enumerated values.
    - `open`
      - : Exposes the internal shadow root DOM for JavaScript (recommended for most use cases).

    - `closed`
      - : Hides the internal shadow root DOM from JavaScript.

    > [!NOTE]
    > The HTML parser creates a `ShadowRoot` object in the DOM for the first `<template>` in a node with this attribute set to an allowed value.
    > If the attribute is not set, or not set to an allowed value — or if a `ShadowRoot` has already been declaratively created in the same parent — then an `HTMLTemplateElement` is constructed.
    > A `HTMLTemplateElement` cannot subsequently be changed into a shadow root after parsing, for example, by setting `HTMLTemplateElement.shadowRootMode`.

    > [!NOTE]
    > You may find the non-standard `shadowroot` attribute in older tutorials and examples that used to be supported in Chrome 90-110. This attribute has since been removed and replaced by the standard `shadowrootmode` attribute.

- `shadowrootclonable`
  - : Sets the value of the [`clonable`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/clonable) property of a [`ShadowRoot`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot) created using this element to `true`.
    If set, a clone of the shadow host (the parent element of this `<template>`) created with `Node.cloneNode()` or `Document.importNode()` will include a shadow root in the copy.

- `shadowrootcustomelementregistry`
  - : Sets the [`customElementRegistry`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/customElementRegistry) property of a [`ShadowRoot`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot) created using this element to `null`, rather than the document's [custom element registry](https://developer.mozilla.org/en-US/docs/Web/API/Document/customElementRegistry).
    This allows a scoped `CustomElementRegistry` to be attached later using `CustomElementRegistry.initialize()`.

- `shadowrootdelegatesfocus`
  - : Sets the value of the [`delegatesFocus`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/delegatesFocus) property of a [`ShadowRoot`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot) created using this element to `true`.
    If this is set and a non-focusable element in the shadow tree is selected, then focus is delegated to the first focusable element in the tree.
    The value defaults to `false`.

- `shadowrootreferencetarget` (experimental) (not standard)
  - : Sets the value of the `referenceTarget` property of a [`ShadowRoot`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot) created using this element. The value should be the ID of an element inside the shadow DOM. If set, target references to the host element from outside the shadow DOM will cause the referenced target element to become the effective target of the reference to the host element.

- `shadowrootserializable`
  - : Sets the value of the [`serializable`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/serializable) property of a [`ShadowRoot`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot) created using this element to `true`.
    If set, the shadow root may be serialized by calling the `Element.getHTML()` or `ShadowRoot.getHTML()` methods with the `options.serializableShadowRoots` parameter set `true`.
    The value defaults to `false`.

- `shadowrootslotassignment` (experimental)
  - : Sets the [`slotAssignment`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot/slotAssignment) property of a [`ShadowRoot`](https://developer.mozilla.org/en-US/docs/Web/API/ShadowRoot) created using this element.
    This is the declarative equivalent of the [`slotAssignment`](https://developer.mozilla.org/en-US/docs/Web/API/Element/attachShadow#slotassignment) option of the `Element.attachShadow()` method.
    - `named`
      - : Elements are automatically assigned to `<slot>` elements within this shadow root.
        This is the default value.

        Elements with the [`slot` attribute](https://developer.mozilla.org/en-US/docs/Web/API/Element/slot) are assigned to the first `<slot>` in the template that has the corresponding `name` attribute.
        If multiple elements specify the same slot name, they are all added to the first slot in the template that has that name, and rendered in the order they are declared.
        All unnamed elements — elements that don't specify a `slot` attribute — are assigned to the default slot in the order they are declared.
        This is the first unnamed `<slot>` in the template.

    - `manual`
      - : Elements are manually assigned to particular slot elements using `HTMLSlotElement.assign()`.
        No automatic assignment takes place.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/template. Licence: CC BY-SA 2.5, code examples CC0.
