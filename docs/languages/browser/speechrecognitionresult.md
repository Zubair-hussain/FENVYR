# SpeechRecognitionResult

The **`SpeechRecognitionResult`** interface of the [Web Speech API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API) represents a single recognition match, which may contain multiple `SpeechRecognitionAlternative` objects.

## Instance properties

- `SpeechRecognitionResult.isFinal` (read-only)
  - : A boolean value that states whether this result is final (true) or not (false) — if so, then this is the final time this result will be returned; if not, then this result is an interim result, and may be updated later on.
- `SpeechRecognitionResult.length` (read-only)
  - : Returns the length of the "array" — the number of `SpeechRecognitionAlternative` objects contained in the result (also referred to as "n-best alternatives".)

## Instance methods

- `SpeechRecognitionResult.item`
  - : A standard getter that allows `SpeechRecognitionAlternative` objects within the result to be accessed via array syntax.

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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognitionResult. Licence: CC BY-SA 2.5, code examples CC0.
