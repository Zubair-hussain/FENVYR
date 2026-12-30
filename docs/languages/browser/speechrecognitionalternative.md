# SpeechRecognitionAlternative

The **`SpeechRecognitionAlternative`** interface of the [Web Speech API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API) represents one possible match for what the user said, as recognized by the speech recognition service.
A `SpeechRecognitionResult` contains one or more alternatives, ordered from most to least confident.

## Instance properties

- `SpeechRecognitionAlternative.transcript` (read-only)
  - : Returns a string containing the transcript of the recognized speech.
- `SpeechRecognitionAlternative.confidence` (read-only)
  - : Returns a numeric estimate between 0 and 1 of how confident the speech recognition system is that the recognition is correct.

## Examples

This code is excerpted from our
[Speech color changer](https://github.com/mdn/dom-examples/blob/main/web-speech-api/speech-color-changer/script.js) example.

```js
recognition.onresult = (event) => {
  const color = event.results[0][0].transcript;
  diagnostic.textContent = `Result received: ${color}.`;
  bg.style.backgroundColor = color;
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognitionAlternative. Licence: CC BY-SA 2.5, code examples CC0.
