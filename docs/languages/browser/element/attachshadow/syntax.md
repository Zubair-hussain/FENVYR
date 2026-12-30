# Element: attachShadow() method: Syntax

```js
attachShadow(options)
```

### Parameters

- `options`
  - : An object which contains the following fields:
    - `mode`
      - : A string specifying the _encapsulation mode_ for the shadow DOM tree.
        This can be one of:
        - `open`
          - : Elements inside the shadow root are accessible from JavaScript via the element's `shadowRoot` property.
        - `closed`
          - : Elements inside the shadow root cannot be accessed from JavaScript via the `shadowRoot` property, which is set to `null`.

    - `clonable` (optional)
      - : A boolean that specifies whether the shadow root is clonable: when set to `true`, the shadow host cloned with `Node.cloneNode()` or `Document.importNode()` will include shadow root in the copy. Its default value is `false`.

    - `customElementRegistry` (optional)
      - : A `CustomElementRegistry` that will be used as the [scoped custom element registry](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements#scoped_custom_element_registries) of the attached shadow root.
        If `null` or `undefined`, the shadow root will use the global registry referenced by `Window.customElements`.

    - `delegatesFocus` (optional)
      - : A boolean that, when set to `true`, specifies behavior that mitigates custom element issues around focusability.
        When a non-focusable part of the shadow DOM is clicked, the first focusable part is given focus, and the shadow host is given any available `:focus` styling. Its default value is `false`.

    - `referenceTarget` (optional) (experimental)
      - : A string value that indicates the effective target of any element reference made against the shadow host from outside the host element. The value should be the ID of an element inside the shadow DOM. If set, target references to the host element from outside the shadow DOM will cause the referenced target element to become the effective target of the reference to the host element.

    - `serializable` (optional)
      - : A boolean that, when set to `true`, indicates that the shadow root is serializable.
        If set, the shadow root may be serialized by calling the `Element.getHTML()` or `ShadowRoot.getHTML()` methods with the `options.serializableShadowRoots` parameter set `true`.
        Its default value is `false`.

    - `slotAssignment` (optional)
      - : A string specifying the _slot assignment mode_ for the shadow DOM tree. This can be one of:
        - `named`
          - : Elements are automatically assigned to `<slot>` elements within this shadow root.
            Any top-level children of the host with a `slot` attribute which matches the `name` attribute of a `<slot>` within this shadow root will be assigned to that slot.
            Any top-level children of the host with no `slot` attribute will be assigned to the first `<slot>` with no `name` attribute (the "default slot"), if one is present.
            This is the default value.
        - `manual`
          - : Elements are manually assigned to particular slot elements using `HTMLSlotElement.assign()`.
            No automatic assignment takes place.

### Return value

Returns a `ShadowRoot` object.

### Exceptions

- `NotSupportedError` `DOMException`
  - : This error may be thrown when you try to attach a shadow root to an element:
    - outside the HTML namespace or that can't have a shadow attached to it.
    - where the element definition static property `disabledFeatures` has been given a value of `"shadow"`.
    - that already has a shadow root that was not created declaratively.
    - that has a [declarative shadow root](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template#declarative_shadow_dom) but the specified `mode` does not match the existing mode.
    - while passing a `customElementRegistry` value that isn't `null` or a locally scoped registry (that you created using `new CustomElementRegistry()`).
      The error would be thrown if you passed the global registry.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/attachShadow. Licence: CC BY-SA 2.5, code examples CC0.
