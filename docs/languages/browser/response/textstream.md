# Response: textStream() method

> This is experimental.

The **`textStream()`** method of the `Response` interface returns a `ReadableStream` that can be used to read the contents of the response body in chunks of UTF-8.

This provides an easier mechanism for streaming the response body than piping the `Response.body` byte stream through a `TextDecoderStream`.

> [!NOTE]
> If invoked on a `Response` with a null body, for example a `` response, `textStream()` will return a valid empty stream.

## Syntax

```js
textStream()
```

### Parameters

None.

### Return value

A `ReadableStream`.

### Exceptions

- `TypeError`
  - : Thrown if the response body is [disturbed or locked](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#locked_and_disturbed_streams).

## Examples

### Reading response body content as a text stream

This example shows how to read a response body as a text stream.

We `fetch()` a URL to get a `Response`, obtain a `ReadableStream` of its body using `textStream()`, then read the text via a reader created using `ReadableStream.getReader()`.

```js
const pElem = document.querySelector("p");

async function streamResponseText(url) {
  const response = await fetch(url);
  const textStream = response.textStream();
  // instead of
  // const textStream = response.body.pipeThrough(new TextDecoderStream());

  const reader = textStream.getReader();

  while (true) {
    const { value, done } = await reader.read();
    if (done) break;
    pElem.textContent += value;
  }
}

streamResponseText("https://www.example.com");
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Response/textStream. Licence: CC BY-SA 2.5, code examples CC0.
