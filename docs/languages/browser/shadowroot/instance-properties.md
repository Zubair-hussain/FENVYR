# ShadowRoot: Instance properties

- `ShadowRoot.activeElement` (read-only)
  - : Returns the `Element` within the shadow tree that has focus.
- `ShadowRoot.adoptedStyleSheets`
  - : Add an array of constructed stylesheets to be used by the shadow DOM subtree.
    These may be shared with other DOM subtrees that share the same parent `Document` node, and the document itself.
- `ShadowRoot.clonable` (read-only)
  - : A boolean that indicates whether the shadow root is clonable.
- `ShadowRoot.customElementRegistry` (read-only)
  - : Returns the `CustomElementRegistry` object associated with this shadow root, or `null` if one has not been set.
- `ShadowRoot.delegatesFocus` (read-only)
  - : A boolean that indicates whether the shadow root delegates focus if a non-focusable node is selected.
- `ShadowRoot.fullscreenElement` (read-only)
  - : The element that's currently in fullscreen mode for this shadow tree.
- `ShadowRoot.host` (read-only)
  - : Returns a reference to the DOM element the `ShadowRoot` is attached to.
- `ShadowRoot.innerHTML`
  - : Sets or returns a reference to the DOM tree inside the `ShadowRoot`.
- `ShadowRoot.mode` (read-only)
  - : The mode of the `ShadowRoot`, either `open` or `closed`.
    This defines whether or not the shadow root's internal features are accessible from JavaScript.
- `ShadowRoot.pictureInPictureElement` (read-only)
  - : Returns the `Element` within the shadow tree that is currently being presented in picture-in-picture mode.
- `ShadowRoot.pointerLockElement` (read-only)
  - : Returns the `Element` set as the target for mouse events while the pointer is locked.
    `null` if lock is pending, pointer is unlocked, or if the target is in another tree.
- `ShadowRoot.referenceTarget` (experimental) (not standard)
  - : A nullable string value that indicates the effective target of any element reference made against the shadow host from outside the host element. The value should be the ID of an element inside the shadow DOM. If set, target references to the host element from outside the shadow DOM will cause the referenced target element to become the effective target of the reference to the host element.
- `ShadowRoot.serializable` (read-only)
  - : A boolean that indicates whether the shadow root is serializable.
    A serializable shadow root inside an element will be serialized by `Element.getHTML()` or `ShadowRoot.getHTML()` when its [`options.serializableShadowRoots`](https://developer.mozilla.org/en-US/docs/Web/API/Element/getHTML#serializableshadowroots) parameter is set `true`.
    This is set when the shadow root is created.
- `ShadowRoot.slotAssignment` (read-only)
  - : Returns a string containing the type of slot assignment, either `manual` or `named`.
- `ShadowRoot.styleSheets` (read-only)
  - : Returns a `StyleSheetList` of `CSSStyleSheet` objects for stylesheets explicitly linked into, or embedded in a shadow tree.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ShadowRoot. Licence: CC BY-SA 2.5, code examples CC0.
