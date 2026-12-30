# SpeechRecognition: Instance methods

_`SpeechRecognition` also inherits methods from its parent interface, `EventTarget`._

- `SpeechRecognition.abort()`
  - : Stops the speech recognition service from listening to incoming audio, and doesn't attempt to return a `SpeechRecognitionResult`.
- `SpeechRecognition.start()`
  - : Starts the speech recognition service listening for incoming audio (from a microphone or an audio track).
    Results are delivered through the `result` event.
- `SpeechRecognition.stop()`
  - : Stops the speech recognition service from listening for incoming audio, and attempts to return a result based on the audio captured so far.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognition. Licence: CC BY-SA 2.5, code examples CC0.
