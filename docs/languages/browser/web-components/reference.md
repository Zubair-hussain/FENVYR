# Web Components: Reference

### Custom elements

- `CustomElementRegistry`
  - : Contains functionality related to custom elements, most notably the `CustomElementRegistry.define()` method used to register new custom elements so they can then be used in your document. The `CustomElementRegistry()` constructor can be used to create scoped registries, and the `CustomElementRegistry.initialize()` method associates a scoped registry with a DOM subtree.
- `Window.customElements`
  - : Returns a reference to the global `CustomElementRegistry` object.
- `Document.customElementRegistry`
  - : The `CustomElementRegistry` associated with the document.
- `Element.customElementRegistry`
  - : The `CustomElementRegistry` associated with the element.
- [Life cycle callbacks](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements#custom_element_lifecycle_callbacks)
  - : Special callback functions defined inside the custom element's class definition, which affect its behavior:
    - `connectedCallback()`
      - : Invoked when the custom element is first connected to the document's DOM.
    - `disconnectedCallback()`
      - : Invoked when the custom element is disconnected from the document's DOM.
    - `adoptedCallback()`
      - : Invoked when the custom element is moved to a new document.
    - `attributeChangedCallback()`
      - : Invoked when one of the custom element's attributes is added, removed, or changed.

- Extensions for creating customized built-in elements
  - : The following extensions are defined:
    - The [`is`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/is) global HTML attribute
      - : Allows you to specify that a standard HTML element should behave like a registered customized built-in element.
    - The "is" option of the `Document.createElement()` method
      - : Allows you to create an instance of a standard HTML element that behaves like a given registered customized built-in element.

- CSS pseudo-classes
  - : Pseudo-classes relating specifically to custom elements:
    - `:defined`
      - : Matches any element that is defined, including built-in elements and custom elements defined with `CustomElementRegistry.define()`.
    - `:host`
      - : Selects the shadow host of the [shadow DOM](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_shadow_DOM) containing the CSS it is used inside.
    - `:host()`
      - : Selects the shadow host of the [shadow DOM](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_shadow_DOM) containing the CSS it is used inside (so you can select a custom element from inside its shadow DOM) — but only if the selector given as the function's parameter matches the shadow host.
    - `:host-context()`
      - : Selects the shadow host of the [shadow DOM](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_shadow_DOM) containing the CSS it is used inside (so you can select a custom element from inside its shadow DOM) — but only if the selector given as the function's parameter matches the shadow host's ancestor(s) in the place it sits inside the DOM hierarchy.
    - `:state()`
      - : Matches custom elements that are in a specified custom state.
        More precisely, it matches anonymous custom elements where the specified state is present in the element's `CustomStateSet`.

- CSS pseudo-elements
  - : Pseudo-elements relating specifically to custom elements:
    - `::part`
      - : Represents any element within a [shadow tree](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_shadow_DOM) that has a matching [`part`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/part) attribute.

### Shadow DOM

- `ShadowRoot`
  - : Represents the root node of a shadow DOM subtree.
- `ShadowRoot.customElementRegistry`
  - : The `CustomElementRegistry` associated with the shadow root. Can be set via the `customElementRegistry` option of `Element.attachShadow()`, or later using `CustomElementRegistry.initialize()`.
- `Element` extensions
  - : Extensions to the `Element` interface related to shadow DOM:
    - The `Element.attachShadow()` method attaches a shadow DOM tree to the specified element.
    - The `Element.shadowRoot` property returns the shadow root attached to the specified element, or `null` if there is no shadow root attached.

- Relevant `Node` additions
  - : Additions to the `Node` interface relevant to shadow DOM:
    - The `Node.getRootNode()` method returns the context object's root, which optionally includes the shadow root if it is available.
    - The `Node.isConnected` property returns a boolean indicating whether or not the Node is connected (directly or indirectly) to the context object, e.g., the `Document` object in the case of the normal DOM, or the `ShadowRoot` in the case of a shadow DOM.

- `Event` extensions
  - : Extensions to the `Event` interface related to shadow DOM:
    - `Event.composed`
      - : Returns `true` if the event will propagate across the shadow DOM boundary into the standard DOM, otherwise `false`.
    - `Event.composedPath`
      - : Returns the event's path (objects on which listeners will be invoked). This does not include nodes in shadow trees if the shadow root was created with `ShadowRoot.mode` closed.

### HTML templates

- `<template>`
  - : Contains an HTML fragment that is not rendered when a containing document is initially loaded, but can be displayed at runtime using JavaScript, mainly used as the basis of custom element structures. The associated DOM interface is `HTMLTemplateElement`.
- `<slot>`
  - : A placeholder inside a web component that you can fill with your own markup, which lets you create separate DOM trees and present them together. The associated DOM interface is `HTMLSlotElement`.
- The [`slot`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/slot) global HTML attribute
  - : Assigns a slot in a shadow DOM shadow tree to an element.
- `Element.assignedSlot`
  - : A read-only attribute which returns a reference to the `<slot>` in which this element is inserted.
- `Text.assignedSlot`
  - : A read-only attribute which returns a reference to the `<slot>` in which this text node is inserted.
- `Element` extensions
  - : Extensions to the `Element` interface related to slots:
    - `Element.slot`
      - : Returns the name of the shadow DOM slot attached to the element.

- CSS pseudo-elements
  - : Pseudo-elements relating specifically to slots:
    - `::slotted`
      - : Matches any content that is inserted into a slot.

- The `slotchange` event
  - : Fired on an `HTMLSlotElement` instance (`<slot>` element) when the node(s) contained in that slot change.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web_components. Licence: CC BY-SA 2.5, code examples CC0.
