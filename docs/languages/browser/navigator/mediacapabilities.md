# Navigator: mediaCapabilities property

The **`mediaCapabilities`** read-only property of the `Navigator` interface references a `MediaCapabilities` object that can expose information about the decoding and encoding capabilities for a given media format and output capabilities.

## Value

A `MediaCapabilities` object.

## Examples

```js
navigator.mediaCapabilities
  .decodingInfo({
    type: "file",
    audio: {
      contentType: "audio/mp3",
      channels: 2,
      bitrate: 132700,
      samplerate: 5200,
    },
  })
  .then((result) => {
    console.log(
      `This configuration is ${result.supported ? "" : "not "}supported,`,
    );
    console.log(`${result.smooth ? "" : "not "}smooth, and`);
    console.log(`${result.powerEfficient ? "" : "not "}power efficient.`);
  });
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/mediaCapabilities. Licence: CC BY-SA 2.5, code examples CC0.
