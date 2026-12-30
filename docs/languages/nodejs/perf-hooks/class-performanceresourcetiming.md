# Performance measurement APIs: Class: PerformanceResourceTiming

* Extends: {PerformanceEntry}

Provides detailed network timing data regarding the loading of an application's
resources.

The constructor of this class is not exposed to users directly.

### `performanceResourceTiming.workerStart`

* Type: {number}

The high resolution millisecond timestamp at immediately before dispatching
the `fetch` request. If the resource is not intercepted by a worker the property
will always return 0.

### `performanceResourceTiming.redirectStart`

* Type: {number}

The high resolution millisecond timestamp that represents the start time
of the fetch which initiates the redirect.

### `performanceResourceTiming.redirectEnd`

* Type: {number}

The high resolution millisecond timestamp that will be created immediately after
receiving the last byte of the response of the last redirect.

### `performanceResourceTiming.fetchStart`

* Type: {number}

The high resolution millisecond timestamp immediately before the Node.js starts
to fetch the resource.

### `performanceResourceTiming.domainLookupStart`

* Type: {number}

The high resolution millisecond timestamp immediately before the Node.js starts
the domain name lookup for the resource.

### `performanceResourceTiming.domainLookupEnd`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
after the Node.js finished the domain name lookup for the resource.

### `performanceResourceTiming.connectStart`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
before Node.js starts to establish the connection to the server to retrieve
the resource.

### `performanceResourceTiming.connectEnd`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
after Node.js finishes establishing the connection to the server to retrieve
the resource.

### `performanceResourceTiming.secureConnectionStart`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
before Node.js starts the handshake process to secure the current connection.

### `performanceResourceTiming.requestStart`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
before Node.js receives the first byte of the response from the server.

### `performanceResourceTiming.finalResponseHeadersStart`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
after Node.js receives the first byte of the final response,
as opposed to an interim response.

### `performanceResourceTiming.firstInterimResponseStart`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
after Node.js receives the first byte of the first interim response, such as
a `103 Early Hints` response.

### `performanceResourceTiming.responseStart`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
after Node.js receives the first byte of the response from the server. This
is `firstInterimResponseStart` when it is non-zero, and
`finalResponseHeadersStart` otherwise.

### `performanceResourceTiming.responseEnd`

* Type: {number}

The high resolution millisecond timestamp representing the time immediately
after Node.js receives the last byte of the resource or immediately before
the transport connection is closed, whichever comes first.

### `performanceResourceTiming.transferSize`

* Type: {number}

A number representing the size (in octets) of the fetched resource. The size
includes the response header fields plus the response payload body.

### `performanceResourceTiming.encodedBodySize`

* Type: {number}

A number representing the size (in octets) received from the fetch
(HTTP or cache), of the payload body, before removing any applied
content-codings.

### `performanceResourceTiming.decodedBodySize`

* Type: {number}

A number representing the size (in octets) received from the fetch
(HTTP or cache), of the message body, after removing any applied
content-codings.

### `performanceResourceTiming.renderBlockingStatus`

* Type: {string}

The render blocking status of the resource. It is either `'blocking'` or `'non-blocking'`.

### `performanceResourceTiming.contentType`

* Type: {string}

The minimized MIME type of the content of the fetched resource, or an empty
string if it cannot be determined.

### `performanceResourceTiming.contentEncoding`

* Type: {string}

The content encoding of the fetched resource, such as `'gzip'` or `'br'`.

### `performanceResourceTiming.toJSON()`

Returns a `object` that is the JSON representation of the
`PerformanceResourceTiming` object

---
Source: Node.js documentation, https://nodejs.org/api/perf_hooks.html. Licence: MIT.
