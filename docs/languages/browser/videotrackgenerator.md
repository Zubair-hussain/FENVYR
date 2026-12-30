# VideoTrackGenerator

> This is experimental.

The **`VideoTrackGenerator`** interface of the [Insertable Streams for MediaStreamTrack API](https://developer.mozilla.org/en-US/docs/Web/API/Insertable_Streams_for_MediaStreamTrack_API) has a `WritableStream` property that acts as a `MediaStreamTrack` source, by consuming a stream of `VideoFrame`s as input.

## Constructor

- `VideoTrackGenerator()` (experimental)
  - : Creates a new `VideoTrackGenerator` object which accepts `VideoFrame` objects.

## Instance properties

- `VideoTrackGenerator.muted` (experimental)
  - : A Boolean property to temporarily halt or resume the generation of video frames in the output track.
- `VideoTrackGenerator.track` (read-only) (experimental)
  - : The output `MediaStreamTrack`.
- `VideoTrackGenerator.writable` (read-only) (experimental)
  - : The input `WritableStream`.

## Examples

The following example is from the article [Unbundling MediaStreamTrackProcessor and VideoTrackGenerator](https://blog.mozilla.org/webrtc/unbundling-mediastreamtrackprocessor-and-videotrackgenerator/). It [transfers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects) a camera `MediaStreamTrack` to a worker for processing. The worker creates a pipeline that applies a sepia tone filter to the video frames and mirrors them. The pipeline culminates in a `VideoTrackGenerator` whose `MediaStreamTrack` is transferred back and played. The media now flows in real time through the transform off the main thread.

```js
const stream = await navigator.mediaDevices.getUserMedia({ video: true });
const [track] = stream.getVideoTracks();
const worker = new Worker("worker.js");
worker.postMessage({ track }, [track]);
const { data } = await new Promise((r) => {
  worker.onmessage = r;
});
video.srcObject = new MediaStream([data.track]);
```

worker.js:

```js
onmessage = async ({ data: { track } }) => {
  const vtg = new VideoTrackGenerator();
  self.postMessage({ track: vtg.track }, [vtg.track]);
  const { readable } = new MediaStreamTrackProcessor({ track });
  await readable
    .pipeThrough(new TransformStream({ transform }))
    .pipeTo(vtg.writable);
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VideoTrackGenerator. Licence: CC BY-SA 2.5, code examples CC0.
