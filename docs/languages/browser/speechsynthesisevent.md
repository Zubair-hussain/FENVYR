# SpeechSynthesisEvent

The **`SpeechSynthesisEvent`** interface of the [Web Speech API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API) contains information about the current state of `SpeechSynthesisUtterance` objects that have been processed in the speech service.

## Constructor

- `SpeechSynthesisEvent()`
  - : Creates a new `SpeechSynthesisEvent`.

## Instance properties

_The `SpeechSynthesisEvent` interface also inherits properties from its parent interface, `Event`._

- `SpeechSynthesisEvent.charIndex` (read-only)
  - : Returns the index position of the character in the `SpeechSynthesisUtterance.text` that was being spoken when the event was triggered.
- `SpeechSynthesisEvent.charLength` (read-only)
  - : Returns the number of characters left to be spoken after the `charIndex` position, if the speaking engine supports it. Returns 0 if the speaking engine can't provide the information.
- `SpeechSynthesisEvent.elapsedTime` (read-only)
  - : Returns the elapsed time in seconds after the `SpeechSynthesisUtterance.text` started being spoken that the event was triggered at.
- `SpeechSynthesisEvent.name` (read-only)
  - : Returns the name associated with certain types of events occurring as the `SpeechSynthesisUtterance.text` is being spoken: the name of the [SSML](https://www.w3.org/TR/speech-synthesis/#S3.3.2) marker reached in the case of a `mark` event, or the type of boundary reached in the case of a `boundary` event.
- `SpeechSynthesisEvent.utterance` (read-only)
  - : Returns the `SpeechSynthesisUtterance` instance that the event was triggered on.

## Instance methods

_The `SpeechSynthesisEvent` interface also inherits methods from its parent interface, `Event`._

## Examples

```js
utterThis.onpause = (event) => {
  const char = event.utterance.text.charAt(event.charIndex);
  console.log(
    `Speech paused at character ${event.charIndex} of "${event.utterance.text}", which is "${char}".`,
  );
};

utterThis.onboundary = (event) => {
  console.log(
    `${event.name} boundary reached after ${event.elapsedTime} seconds.`,
  );
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechSynthesisEvent. Licence: CC BY-SA 2.5, code examples CC0.
