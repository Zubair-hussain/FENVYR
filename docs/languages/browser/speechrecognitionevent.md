# SpeechRecognitionEvent

The **`SpeechRecognitionEvent`** interface of the [Web Speech API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API) represents the event object for the `result` and `nomatch` events, and contains all the data associated with an interim or final speech recognition result.

## Constructor

- `SpeechRecognitionEvent()`
  - : Creates a new `SpeechRecognitionEvent` object.

## Instance properties

_`SpeechRecognitionEvent` also inherits properties from its parent interface, `Event`._

- `SpeechRecognitionEvent.resultIndex` (read-only)
  - : Returns the lowest index value result in the `SpeechRecognitionResultList` "array" that has actually changed.
- `SpeechRecognitionEvent.results` (read-only)
  - : Returns a `SpeechRecognitionResultList` object representing all the speech recognition results for the current session.

## Examples

This code is excerpted from our [Speech color changer](https://github.com/mdn/dom-examples/blob/main/web-speech-api/speech-color-changer/script.js) example.

```js
recognition.onresult = (event) => {
  const color = event.results[0][0].transcript;
  diagnostic.textContent = `Result received: ${color}.`;
  bg.style.backgroundColor = color;
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognitionEvent. Licence: CC BY-SA 2.5, code examples CC0.
