# HTMLElement: Instance properties

_Also inherits properties from its parent, `Element`._

- `HTMLElement.accessKey`
  - : A string representing the access key assigned to the element.
- `HTMLElement.accessKeyLabel` (read-only)
  - : Returns a string containing the element's assigned access key.
- `HTMLElement.anchorElement` (read-only)&nbsp;(not standard) (experimental)
  - : Returns a reference to the element's anchor element, or `null` if it doesn't have one.
- `HTMLElement.attributeStyleMap` (read-only)
  - : A `StylePropertyMap` representing the declarations of the element's [`style`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/style) attribute.
- `HTMLElement.autocapitalize`
  - : A string that represents the element's capitalization behavior for user input. Valid values are: `none`, `off`, `on`, `characters`, `words`, `sentences`.
- `HTMLElement.autofocus`
  - : A boolean value reflecting the [`autofocus`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#autofocus) HTML global attribute, which indicates whether the control should be focused when the page loads, or when dialog or popover become shown if specified in an element inside `<dialog>` elements or elements whose popover attribute is set.
- `HTMLElement.autocorrect`
  - : A boolean that represents whether or not text input by a user should be automatically corrected.
    This reflects the [`autocorrect`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/autocorrect) HTML global attribute.
- `HTMLElement.containerTiming` (experimental)
  - : A string that marks the element as a container root for observation in the `PerformanceContainerTiming` API.
    This reflects the [`containertiming`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/containertiming) HTML global attribute.
- `HTMLElement.containerTimingIgnore` (experimental)
  - : A boolean value that excludes the element and its descendants from contributing to the timing of any ancestor container root.
    This reflects the [`containertimingignore`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/containertimingignore) HTML global attribute.
- `HTMLElement.contentEditable`
  - : A string, where a value of `true` means the element is editable and a value of `false` means it isn't.
- `HTMLElement.dataset` (read-only)
  - : Returns a `DOMStringMap` with which script can read and write the element's [custom data attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/How_to/Use_data_attributes) (`data-*`).
- `HTMLElement.dir`
  - : A string, reflecting the `dir` global attribute, representing the directionality of the element. Possible values are `"ltr"`, `"rtl"`, and `"auto"`.
- `HTMLElement.draggable`
  - : A boolean value indicating if the element can be dragged.
- `HTMLElement.editContext` (experimental)
  - : Returns the `EditContext` associated with the element, or `null` if there isn't one.
- `HTMLElement.enterKeyHint`
  - : A string defining what action label (or icon) to present for the enter key on virtual keyboards.
- `HTMLElement.headingOffset`
  - : A number reflecting the value of the element's [`headingoffset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/headingoffset) attribute, which increases the computed heading level of the heading elements inside the element.
- `HTMLElement.headingReset`
  - : A boolean value reflecting the value of the element's [`headingreset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/headingreset) attribute, which stops the heading offsets of ancestor elements from applying to the heading elements inside the element.
- `HTMLElement.hidden`
  - : A string or boolean value reflecting the value of the element's [`hidden`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/hidden) attribute.
- `HTMLElement.inert`
  - : A boolean value indicating whether the user agent must act as though the given node is absent for the purposes of user interaction events, in-page text searches ("find in page"), and text selection.
- `HTMLElement.innerText`
  - : Represents the rendered text content of a node and its descendants.
    As a getter, it approximates the text the user would get if they highlighted the contents of the element with the cursor and then copied it to the clipboard.
    As a setter, it replaces the content inside the selected element, converting any line breaks into `<br>` elements.
- `HTMLElement.inputMode`
  - : A string value reflecting the value of the element's [`inputmode`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/inputmode) attribute.
- `HTMLElement.isContentEditable` (read-only)
  - : Returns a boolean value indicating whether or not the content of the element can be edited.
- `HTMLElement.lang`
  - : A string representing the language of an element's attributes, text, and element contents.
- `HTMLElement.nonce`
  - : Returns the cryptographic number used once that is used by Content Security Policy to determine whether a given fetch will be allowed to proceed.
- `HTMLElement.offsetHeight` (read-only)
  - : Returns a `double` containing the height of an element, relative to the layout.
- `HTMLElement.offsetLeft` (read-only)
  - : Returns a `double`, the distance from this element's left border to its `offsetParent`'s left border.
- `HTMLElement.offsetParent` (read-only)
  - : An `Element` that is the element from which all offset calculations are currently computed.
- `HTMLElement.offsetTop` (read-only)
  - : Returns a `double`, the distance from this element's top border to its `offsetParent`'s top border.
- `HTMLElement.offsetWidth` (read-only)
  - : Returns a `double` containing the width of an element, relative to the layout.
- `HTMLElement.outerText`
  - : Represents the rendered text content of a node and its descendants.
    As a getter, it is the same as `HTMLElement.innerText` (it represents the rendered text content of an element and its descendants).
    As a setter, it replaces the selected node and its contents with the given value, converting any line breaks into `<br>` elements.
- `HTMLElement.popover`
  - : Gets and sets an element's popover state via JavaScript (`"auto"`, `"hint"`, or `"manual"`), and can be used for feature detection. Reflects the value of the [`popover`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) global HTML attribute.
- `HTMLElement.spellcheck`
  - : A boolean value that controls the [spell-checking](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/spellcheck) hint. It is available on all HTML elements, though it doesn't affect all of them.
- `HTMLElement.style`
  - : A `CSSStyleDeclaration` representing the declarations of the element's [`style`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/style) attribute.
- `HTMLElement.tabIndex`
  - : A `long` representing the position of the element in the tabbing order.
- `HTMLElement.title`
  - : A string containing the text that appears in a popup box when mouse is over the element.
- `HTMLElement.translate`
  - : A boolean value representing the translation.
- `HTMLElement.virtualKeyboardPolicy` (experimental)
  - : A string indicating the on-screen virtual keyboard behavior on devices such as tablets, mobile phones, or other devices where a hardware keyboard may not be available, if the element's content is editable (for example, it is an `<input>` or `<textarea>` element, or an element with the [`contenteditable`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/contenteditable) attribute set).
- `HTMLElement.writingSuggestions`
  - : A string indicating if browser-provided writing suggestions should be enabled under the scope of the element or not.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement. Licence: CC BY-SA 2.5, code examples CC0.
