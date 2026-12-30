# RTCRtpScriptTransformer: Instance properties

- `RTCRtpScriptTransformer.readable` (read-only)
  - : A `ReadableStream` on which encoded frames from the WebRTC sender or receiver pipelines may be enqueued.
- `RTCRtpScriptTransformer.writable` (read-only)
  - : A `WritableStream` that encoded frames should be piped to.
- `RTCRtpScriptTransformer.options` (read-only)
  - : Options passed from the [`RTCRtpScriptTransform` constructor](https://developer.mozilla.org/en-US/docs/Web/API/RTCRtpScriptTransform/RTCRtpScriptTransform), which are used to configure transform code based on whether incoming or outgoing frames are being processed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCRtpScriptTransformer. Licence: CC BY-SA 2.5, code examples CC0.
