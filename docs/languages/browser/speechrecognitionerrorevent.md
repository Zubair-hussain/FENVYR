# SpeechRecognitionErrorEvent

The **`SpeechRecognitionErrorEvent`** interface of the [Web Speech API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API) represents error messages from the recognition service.

## Constructor

- `SpeechRecognitionErrorEvent()`
  - : Creates a new `SpeechRecognitionErrorEvent` object.

## Instance properties

_`SpeechRecognitionErrorEvent` also inherits properties from its parent interface, `Event`._

- `SpeechRecognitionErrorEvent.error` (read-only)
  - : Returns the type of error raised.
- `SpeechRecognitionErrorEvent.message` (read-only)
  - : Returns a message describing the error in more detail.

## Examples

```js
const recognition = new SpeechRecognition();

recognition.onerror = (event) => {
  console.log(`Speech recognition error detected: ${event.error}`);
  console.log(`Additional information: ${event.message}`);
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognitionErrorEvent. Licence: CC BY-SA 2.5, code examples CC0.
