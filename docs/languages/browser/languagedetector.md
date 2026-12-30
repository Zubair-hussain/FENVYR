# LanguageDetector

> This is experimental.

The **`LanguageDetector`** interface of the `Translator and Language Detector APIs` contains all the language detection functionality, including checking AI model availability, creating a new `LanguageDetector` instance, using it to detect a language, and more.

## Instance properties

- `inputQuota` (read-only) (experimental)
  - : The input quota available to the browser for detecting languages.
- `expectedInputLanguages` (read-only) (experimental)
  - : The expected languages to be detected in the input text.

## Static methods

- `availability()` (experimental)
  - : Returns an enumerated value that indicates whether the browser AI model supports a given `LanguageDetector` configuration.
- `create()` (experimental)
  - : Creates a new `LanguageDetector` instance to detect languages.

## Instance methods

- `destroy()` (experimental)
  - : Releases the resources assigned to the `LanguageDetector` instance it is called on and stops any further activity on it.
- `detect()` (experimental)
  - : Detects the closest matching language or languages that a given text string is most likely to be written in.
- `measureInputUsage()` (experimental)
  - : Reports how much input quota would be used by a language detection operation for a given text input.

## Examples

See [Using the Translator and Language Detector APIs](https://developer.mozilla.org/en-US/docs/Web/API/Translator_and_Language_Detector_APIs/Using) for a complete example.

### Creating a `LanguageDetector` instance

```js
const detector = await LanguageDetector.create({
  expectedInputLanguages: ["en-US", "zh"],
});
```

> [!NOTE]
> Different implementations will likely support different languages.

### Detecting languages

```js
const results = await detector.detect(myTextString);

results.forEach((result) => {
  console.log(`${result.detectedLanguage}: ${result.confidence}`);
});

// Results in logs like this:
// la: 0.8359838724136353
// es: 0.017705978825688362
// sv: 0.012977192178368568
// en: 0.011148443445563316
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/LanguageDetector. Licence: CC BY-SA 2.5, code examples CC0.
