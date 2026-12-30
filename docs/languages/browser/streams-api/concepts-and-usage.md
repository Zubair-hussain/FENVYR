# Streams API: Concepts and usage

Streaming involves breaking a resource that you want to receive over a network down into small chunks, then processing it bit by bit. Browsers already do this when receiving media assets — videos buffer and play as more of the content downloads, and sometimes you'll see images display gradually as more is loaded too.

But this capability has never been available to JavaScript before. Previously, if we wanted to process a resource of some kind (video, text file, etc.), we'd have to download the entire file, wait for it to be deserialized into a suitable format, then process all the data.

With the Streams API, you can start processing raw data with JavaScript bit by bit, as soon as it is available, without needing to generate a buffer, string, or blob.

![The basic concept of the stream API is data is fetched from the network in several data packets. The data is processed, and then sent to the browser in a stream of data packets.](concept.png)

There are more advantages too — you can detect when streams start or end, chain streams together, handle errors and cancel streams as required, and react to the speed at which the stream is being read.

The usage of Streams hinges on making responses available as streams. For example, the response body returned by a successful [fetch request](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch) is a `ReadableStream` that can be read by a reader created with `ReadableStream.getReader()`.

More complicated uses involve creating your own stream using the `ReadableStream()` constructor, for example to process data inside a [service worker](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API).

You can also write data to streams using `WritableStream`.

> [!NOTE]
> You can find a lot more details about the theory and practice of streams in our articles — [Streams API concepts](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Concepts), [Using readable streams](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_readable_streams), [Using readable byte streams](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_readable_byte_streams), and [Using writable streams](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_writable_streams).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Streams_API. Licence: CC BY-SA 2.5, code examples CC0.
