# PerformanceResourceTiming: Instance properties

### Inherited from `PerformanceEntry`

This interface extends the following `PerformanceEntry` properties for resource performance entry types by qualifying and constraining them as follows:

- `PerformanceEntry.duration` (read-only)
  - : Returns a `timestamp` that is the difference between the `responseEnd` and the `startTime` properties.
- `PerformanceEntry.entryType` (read-only)
  - : Returns `"resource"`.
- `PerformanceEntry.name` (read-only)
  - : Returns the resource's URL.
- `PerformanceEntry.startTime` (read-only)
  - : Returns the `timestamp` for the time a resource fetch started. If there are no HTTP redirects or their timing information is not exposed, this value is equivalent to `PerformanceResourceTiming.fetchStart`. Otherwise, this value can be earlier than `fetchStart`.

### Timestamps

The interface supports the following timestamp properties which you can see in the diagram and are listed in the order in which they are recorded for the fetching of a resource. An alphabetical listing is shown in the navigation, at left.

![Timestamp diagram listing timestamps in the order in which they are recorded for the fetching of a resource](https://mdn.github.io/shared-assets/images/diagrams/api/performance/resource-timing/timestamp-diagram.svg)

- `PerformanceResourceTiming.redirectStart` (read-only)
  - : A `DOMHighResTimeStamp` that represents the start time of the fetch which initiates the redirect.
- `PerformanceResourceTiming.redirectEnd` (read-only)
  - : A `DOMHighResTimeStamp` immediately after receiving the last byte of the response of the last redirect.
- `PerformanceResourceTiming.workerStart` (read-only)
  - : Returns a `DOMHighResTimeStamp` immediately before dispatching the `FetchEvent` if a Service Worker thread is already running, or immediately before starting the Service Worker thread if it is not already running. If the resource is not intercepted by a Service Worker the property will always return 0.
- `PerformanceResourceTiming.fetchStart` (read-only)
  - : A `DOMHighResTimeStamp` immediately before the browser starts to fetch the resource. If there are no HTTP redirects or their timing information is not exposed, this value is equivalent to `PerformanceEntry.startTime`. Otherwise, this value can be later than `startTime`.
- `PerformanceResourceTiming.domainLookupStart` (read-only)
  - : A `DOMHighResTimeStamp` immediately before the browser starts the domain name lookup for the resource.
- `PerformanceResourceTiming.domainLookupEnd` (read-only)
  - : A `DOMHighResTimeStamp` representing the time immediately after the browser finishes the domain name lookup for the resource.
- `PerformanceResourceTiming.connectStart` (read-only)
  - : A `DOMHighResTimeStamp` immediately before the browser starts to establish the connection to the server to retrieve the resource.
- `PerformanceResourceTiming.secureConnectionStart` (read-only)
  - : A `DOMHighResTimeStamp` immediately before the browser starts the handshake process to secure the current connection.
- `PerformanceResourceTiming.connectEnd` (read-only)
  - : A `DOMHighResTimeStamp` immediately after the browser finishes establishing the connection to the server to retrieve the resource.
- `PerformanceResourceTiming.requestStart` (read-only)
  - : A `DOMHighResTimeStamp` immediately before the browser starts requesting the resource from the server.
- `PerformanceResourceTiming.firstInterimResponseStart` (read-only)
  - : A `DOMHighResTimeStamp` that represents the interim response time (for example, 100 Continue or 103 Early Hints).
- `PerformanceResourceTiming.responseStart` (read-only)
  - : A `DOMHighResTimeStamp` immediately after the browser receives the first byte of the response from the server (which may be an interim response).
- `PerformanceResourceTiming.finalResponseHeadersStart` (read-only)
  - : A `DOMHighResTimeStamp` that represents the final headers response time (for example, 200 Success), after any interim response time.
- `PerformanceResourceTiming.responseEnd` (read-only)
  - : A `DOMHighResTimeStamp` immediately after the browser receives the last byte of the resource or immediately before the transport connection is closed, whichever comes first.

### Additional resource information

Additionally, this interface exposes the following properties containing more information about a resource:

- `PerformanceResourceTiming.contentType` (read-only)
  - : A string representing a minimized and standardized version of the MIME-type of the fetched resource.
- `PerformanceResourceTiming.contentEncoding` (read-only) (experimental)
  - : A string representing the `Content-Encoding` of the fetched resource.
- `PerformanceResourceTiming.decodedBodySize` (read-only)
  - : A number that is the size (in octets) received from the fetch (HTTP or cache) of the message body, after removing any applied content encoding.
- `PerformanceResourceTiming.deliveryType` (read-only)
  - : Indicates how the resource was delivered — for example from the cache or from a navigational prefetch.
- `PerformanceResourceTiming.encodedBodySize` (read-only)
  - : A number representing the size (in octets) received from the fetch (HTTP or cache), of the payload body, before removing any applied content encodings.
- `PerformanceResourceTiming.initiatorType` (read-only)
  - : A string representing the web platform feature that initiated the performance entry.
- `PerformanceResourceTiming.nextHopProtocol` (read-only)
  - : A string representing the network protocol used to fetch the resource, as identified by the [ALPN Protocol ID (RFC7301)](https://datatracker.ietf.org/doc/html/rfc7301).
- `PerformanceResourceTiming.renderBlockingStatus` (read-only)
  - : A string representing the render-blocking status. Either `"blocking"` or `"non-blocking"`.
- `PerformanceResourceTiming.responseStatus` (read-only)
  - : A number representing the HTTP response status code returned when fetching the resource.
- `PerformanceResourceTiming.transferSize` (read-only)
  - : A number representing the size (in octets) of the fetched resource. This is the size of the response body plus a fixed value that stands in for the size of the response headers.
- `PerformanceResourceTiming.serverTiming` (read-only)
  - : An array of `PerformanceServerTiming` entries containing server timing metrics.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceResourceTiming. Licence: CC BY-SA 2.5, code examples CC0.
