# Document: Events

Listen to these events using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface. In addition to the events listed below, many events can bubble from `nodes` contained in the document tree.

- `afterscriptexecute` (not standard) (deprecated)
  - : Fired when a static `<script>` element finishes executing its script
- `beforescriptexecute` (not standard) (deprecated)
  - : Fired when a static `<script>` is about to start executing.
- `prerenderingchange` (experimental)
  - : Fired on a prerendered document when it is activated (i.e., the user views the page).
- `securitypolicyviolation`
  - : Fired when a content security policy is violated.
- `visibilitychange`
  - : Fired when the content of a tab has become visible or has been hidden.

### Fullscreen events

- `fullscreenchange`
  - : Fired when the `Document` transitions into or out of [fullscreen](https://developer.mozilla.org/en-US/docs/Web/API/Fullscreen_API/Guide) mode.
- `fullscreenerror`
  - : Fired if an error occurs while attempting to switch into or out of [fullscreen](https://developer.mozilla.org/en-US/docs/Web/API/Fullscreen_API/Guide) mode.

### Load & unload events

- `DOMContentLoaded`
  - : Fired when the document has been completely loaded and parsed, without waiting for stylesheets, images, and subframes to finish loading.
- `readystatechange`
  - : Fired when the `readyState` attribute of a document has changed.

### Pointer lock events

- `pointerlockchange`
  - : Fired when the pointer is locked/unlocked.
- `pointerlockerror`
  - : Fired when locking the pointer failed.

### Scroll events

- `scroll`
  - : Fired when the document view or an element has been scrolled.
- `scrollend`
  - : Fired when the document view or an element has completed scrolling.
- `scrollsnapchange` (experimental)
  - : Fired on the scroll container at the end of a scrolling operation when a new scroll snap target has been selected.
- `scrollsnapchanging` (experimental)
  - : Fired on the scroll container when the browser determines a new scroll snap target is pending, i.e., it will be selected when the current scroll gesture ends.

### Selection events

- `selectionchange`
  - : Fired when the current text selection on a document is changed.

### Bubbled events

Not all events that bubble can reach the `Document` object. Only the following do and can be listened for on the `Document` object:

- `abort`
- `auxclick`
- `beforeinput`
- `beforematch`
- `beforetoggle`
- `blur`
- `cancel`
- `canplay`
- `canplaythrough`
- `change`
- `click`
- `close`
- `contextlost`
- `contextmenu`
- `contextrestored`
- `copy`
- `cuechange`
- `cut`
- `dblclick`
- `drag`
- `dragend`
- `dragenter`
- `dragleave`
- `dragover`
- `dragstart`
- `drop`
- `durationchange`
- `emptied`
- `ended`
- `error`
- `focus`
- `formdata`
- `input`
- `invalid`
- `keydown`
- `keypress`
- `keyup`
- `load`
- `loadeddata`
- `loadedmetadata`
- `loadstart`
- `mousedown`
- `mouseenter`
- `mouseleave`
- `mousemove`
- `mouseout`
- `mouseover`
- `mouseup`
- `paste`
- `pause`
- `play`
- `playing`
- `progress`
- `ratechange`
- `reset`
- `resize`
- `scroll`
- `scrollend`
- `securitypolicyviolation`
- `seeked`
- `seeking`
- `select`
- `slotchange`
- `stalled`
- `submit`
- `suspend`
- `timeupdate`
- `toggle`
- `volumechange`
- `waiting`
- `wheel`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document. Licence: CC BY-SA 2.5, code examples CC0.
