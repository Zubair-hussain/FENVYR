# SpeechRecognition: Instance properties

_`SpeechRecognition` also inherits properties from its parent interface, `EventTarget`._

- `SpeechRecognition.lang`
  - : Returns and sets the language of the current `SpeechRecognition`. If not specified, this defaults to the HTML [`lang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang) attribute value, or the user agent's language setting if that isn't set either.
- `SpeechRecognition.continuous`
  - : Controls whether continuous results are returned for each recognition, or only a single result. Defaults to single (`false`.)
- `SpeechRecognition.interimResults`
  - : Controls whether interim results should be returned (`true`) or not (`false`.) Interim results are results that are not yet final (e.g., the `SpeechRecognitionResult.isFinal` property is `false`.)
- `SpeechRecognition.maxAlternatives`
  - : Sets the maximum number of `SpeechRecognitionAlternative`s provided per result. The default value is 1.
- `SpeechRecognition.phrases`
  - : Sets an array of `SpeechRecognitionPhrase` objects to be used for [contextual biasing](https://developer.mozilla.org/en-US/docs/Web/API/Web_Speech_API/Using_the_Web_Speech_API#contextual_biasing_in_speech_recognition).
- `SpeechRecognition.processLocally`
  - : Specifies whether speech recognition must be performed locally on the user's device.
- `SpeechRecognition.unspokenPunctuation`
  - : Specifies whether the speech recognition engine will infer and insert punctuation marks based on the user's natural speech patterns.

### Deprecated properties

The concept of grammar has been removed from the Web Speech API. Related features remain in the specification and are still recognized by supporting browsers for backwards compatibility, but they have no effect on speech recognition services.

- `SpeechRecognition.grammars`
  - : Represents a collection of `SpeechGrammar` objects.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SpeechRecognition. Licence: CC BY-SA 2.5, code examples CC0.
