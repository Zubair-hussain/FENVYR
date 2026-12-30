# OfflineAudioCompletionEvent

The [Web Audio API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API) `OfflineAudioCompletionEvent` interface represents events that occur when the processing of an `OfflineAudioContext` is terminated. The `complete` event uses this interface.

> [!NOTE]
> This interface is marked as deprecated; it is still supported for legacy reasons, but it will soon be superseded when the promise version of `OfflineAudioContext.startRendering` is supported in browsers, which will no longer need it.

## Constructor

- `OfflineAudioCompletionEvent()`
  - : Creates a new `OfflineAudioCompletionEvent` object instance.

## Instance properties

_Also inherits properties from its parent, `Event`_.

- `OfflineAudioCompletionEvent.renderedBuffer` (read-only)
  - : An `AudioBuffer` containing the result of processing an `OfflineAudioContext`.

## Instance methods

_Inherits methods from its parent, `Event`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/OfflineAudioCompletionEvent. Licence: CC BY-SA 2.5, code examples CC0.
