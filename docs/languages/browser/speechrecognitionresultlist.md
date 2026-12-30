# SpeechRecognitionResultList

The **`SpeechRecognitionResultList`** interface of the [Web Speech API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API) represents a collection of `SpeechRecognitionResult` objects.
If recognition isn't in `continuous` mode, it contains only one result.

## Instance properties

- `SpeechRecognitionResultList.length` (read-only)
  - : Returns the length of the "array" — the number of `SpeechRecognitionResult` objects in the list.

## Instance methods

- `SpeechRecognitionResultList.item`
  - : A standard getter that allows `SpeechRecognitionResult` objects in the list to be accessed via array syntax.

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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognitionResultList. Licence: CC BY-SA 2.5, code examples CC0.
