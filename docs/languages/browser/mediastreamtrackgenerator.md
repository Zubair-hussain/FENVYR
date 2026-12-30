# MediaStreamTrackGenerator

> This is experimental.
> This is not standard.

> [!NOTE]
> Consider using `VideoTrackGenerator` instead.

The **`MediaStreamTrackGenerator`** interface of the [Insertable Streams for MediaStreamTrack API](https://developer.mozilla.org/en-US/docs/Web/API/Insertable_Streams_for_MediaStreamTrack_API) creates a `WritableStream` that acts as a `MediaStreamTrack` source.
The object consumes a stream of media frames as input, which can be audio or video frames.

## Constructor

- `MediaStreamTrackGenerator()` (experimental) (not standard)
  - : Creates a new `MediaStreamTrackGenerator` object which accepts either `VideoFrame` or `AudioData` objects.

## Instance properties

_This interface also inherits properties from `MediaStreamTrack`._

- `MediaStreamTrackGenerator.writable` (experimental) (not standard)
  - : A `WritableStream`.

## Instance methods

_This interface doesn't implement any specific methods, but inherits methods from `MediaStreamTrack`._

## Examples

The following example is from the article [Insertable streams for MediaStreamTrack](https://developer.chrome.com/docs/capabilities/web-apis/mediastreamtrack-insertable-media-processing), and demonstrates a barcode scanner application, which process barcodes and highlights them before writing the transformed frames to the writable stream of `MediaStreamTrackGenerator.writable`.

```js
const stream = await getUserMedia({ video: true });
const videoTrack = stream.getVideoTracks()[0];

const trackProcessor = new MediaStreamTrackProcessor({ track: videoTrack });
const trackGenerator = new MediaStreamTrackGenerator({ kind: "video" });

const transformer = new TransformStream({
  async transform(videoFrame, controller) {
    const barcodes = await detectBarcodes(videoFrame);
    const newFrame = highlightBarcodes(videoFrame, barcodes);
    videoFrame.close();
    controller.enqueue(newFrame);
  },
});

trackProcessor.readable
  .pipeThrough(transformer)
  .pipeTo(trackGenerator.writable);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaStreamTrackGenerator. Licence: CC BY-SA 2.5, code examples CC0.
