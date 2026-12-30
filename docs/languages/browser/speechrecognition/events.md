# SpeechRecognition: Events

Listen to these events using [`addEventListener()`](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener) or by assigning an event listener to the `oneventname` property of this interface.

- [`audiostart`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/audiostart_event)
  - : Fired when the user agent has started to capture audio.
- [`audioend`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/audioend_event)
  - : Fired when the user agent has finished capturing audio.
- [`end`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/end_event)
  - : Fired when the speech recognition service has disconnected.
- [`error`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/error_event)
  - : Fired when a speech recognition error occurs.
- [`nomatch`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/nomatch_event)
  - : Fired when the speech recognition service returns a final result with no significant recognition. This may involve some degree of recognition, which doesn't meet or exceed the `confidence` threshold.
- [`result`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/result_event)
  - : Fired when the speech recognition service returns a result, which can be final or interim (if `interimResults` is `true`).
- [`soundstart`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/soundstart_event)
  - : Fired when any sound — recognizable speech or not — has been detected.
- [`soundend`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/soundend_event)
  - : Fired when any sound — recognizable speech or not — has stopped being detected.
- [`speechstart`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/speechstart_event)
  - : Fired when sound that is recognized by the speech recognition service as speech has been detected.
- [`speechend`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/speechend_event)
  - : Fired when speech recognized by the speech recognition service has stopped being detected.
- [`start`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/start_event)
  - : Fired when the speech recognition service begins listening for audio to recognize.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognition. Licence: CC BY-SA 2.5, code examples CC0.
