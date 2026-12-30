# Media Source API: Concepts and usage

Playing video and audio has been available in web applications without plugins for a few years now, but the basic features offered have really only been useful for playing single whole tracks. We can't, for example, combine/split arraybuffers. Streaming media has up until recently been the domain of Flash, with technologies like Flash Media Server serving video streams using the RTMP protocol.

### The MSE standard

With Media Source Extensions (MSE), this is changing. MSE allows us to replace the usual single progressive `src` URI fed to media elements with a reference to a `MediaSource` object, which is a container for information like the ready state of the media for being played, and references to multiple `SourceBuffer` objects that represent the different chunks of media that make up the entire stream. MSE gives us finer-grained control over how much and how often content is fetched, and some control over memory usage details, such as when buffers are evicted. It lays the groundwork for adaptive bitrate streaming clients (such as those using DASH or HLS) to be built on its extensible API.

Creating assets that work with MSE in modern browsers is a laborious process, taking significant time, computing power, and energy. The usage of external utilities to massage the content into a suitable format is required. While browser support for the various media containers with MSE is spotty, usage of the H.264 video codec, AAC audio codec, and MP4 container format is a common baseline. MSE also provides an API for runtime detection of container and codec support.

If you do not require explicit control of video quality over time, the rate at which content is fetched, or the rate at which memory is evicted, then the `<video>` and `<source>` tags may well be a simple and adequate solution.

### Byte stream formats

Media data that you append to a `SourceBuffer` must be in a format that the browser supports. Each format defines how the data is split into initialization segments, which describe the tracks and codecs, and media segments, which contain the timed audio or video data.

The [MSE Byte Stream Format Registry](https://w3c.github.io/mse-byte-stream-format-registry/) lists the formats that MSE implementations can support, and the MIME types used to select them:

- [WebM](https://w3c.github.io/mse-byte-stream-format-webm/): `audio/webm` and `video/webm`.
- [ISO BMFF](https://w3c.github.io/mse-byte-stream-format-isobmff/) (fragmented MP4): `audio/mp4` and `video/mp4`.
- [MPEG-2 Transport Streams](https://w3c.github.io/mse-byte-stream-format-mp2t/): `audio/mp2t` and `video/mp2t`.
- [MPEG audio](https://w3c.github.io/mse-byte-stream-format-mpeg-audio/): `audio/mpeg` for MP3 and the other MPEG-1, MPEG-2, and MPEG-2.5 audio layers, and `audio/aac` for AAC audio in ADTS frames.

Browsers aren't required to support any particular format or codec. MP4 with H.264 video and AAC audio is widely supported, for example `video/mp4; codecs="avc1.42E01E, mp4a.40.2"`. You can check whether a type (and its codecs) is supported on the current browser using `MediaSource.isTypeSupported()`, before passing it to `MediaSource.addSourceBuffer()`.

The MPEG audio formats differ from the others in two ways:

- They don't take a [`codecs` parameter](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Formats/codecs_parameter): pass just `audio/mpeg` or `audio/aac`.
- Their data has no timestamps, so the browser generates them from the order in which the data is appended. The `mode` of a `SourceBuffer` for these types is `sequence`, and can't be changed to `segments`.

### DASH

Dynamic Adaptive Streaming over HTTP (DASH) is a protocol for specifying how adaptive content should be fetched. It is effectively a layer built on top of MSE for building adaptive bitrate streaming clients. While there are other protocols available (such as HTTP Live Streaming (HLS)), DASH has the most platform support.

DASH moves lots of logic out of the network protocol and into the client-side application logic, using the simpler HTTP protocol to fetch files. Indeed, one can support DASH with a simple static file server, which is also great for CDNs. This is in direct contrast with previous streaming solutions that required expensive licenses for proprietary non-standard client/server protocol implementations.

The two most common use cases for DASH involve watching content "on demand" or "live." On demand allows a developer to take their time transcoding the assets into multiple resolutions of various quality.

Live profile content can introduce latency due to its transcoding and broadcasting, so DASH is not suitable for real-time communication like [WebRTC](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API) is. It can however support significantly more client connections than WebRTC.

There are numerous available free and open-source tools for transcoding content and preparing it for use with DASH, DASH file servers, and DASH client libraries written in JavaScript. The [DASH Adaptive Streaming for HTML video](https://developer.mozilla.org/en-US/docs/Web/API/Media_Source_Extensions_API/DASH_Adaptive_Streaming) article provides an example of how to use DASH with MSE.

### Availability in workers

Starting with Chrome 108, MSE features are available in dedicated `web workers`, which allows for improved performance when manipulating `MediaSource`s and `SourceBuffer`s. To play back the media, the `MediaSource.handle` property is used to get a reference to a `MediaSourceHandle` object, a proxy for the `MediaSource` that can be transferred back to the main thread and attached to a media element via its `HTMLMediaElement.srcObject` property.

See [MSE-in-Workers Demo by Matt Wolenetz](https://wolenetz.github.io/mse-in-workers-demo/mse-in-workers-demo.html) for a live example.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Media_Source_Extensions_API. Licence: CC BY-SA 2.5, code examples CC0.
