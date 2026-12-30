# RTCCertificate

The **`RTCCertificate`** interface of the [WebRTC API](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API) provides an object representing a certificate that an `RTCPeerConnection` uses to authenticate.

`RTCCertificate` is a serializable object, so it can be cloned with `structuredClone()` or copied between [Workers](https://developer.mozilla.org/en-US/docs/Web/API/Worker) using `postMessage()`.

## Instance properties

- `RTCCertificate.expires` (read-only)
  - : Returns the expiration date of the certificate.

## Instance methods

- `RTCCertificate.getFingerprints()`
  - : Returns an array of certificate fingerprints, calculated using the different algorithms supported by the browser.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCCertificate. Licence: CC BY-SA 2.5, code examples CC0.
