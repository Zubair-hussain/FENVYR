# XMLHttpRequest

`XMLHttpRequest` (XHR) objects are used to interact with servers. You can retrieve data from a URL without having to do a full page refresh. This enables a Web page to update just part of a page without disrupting what the user is doing.

Despite its name, `XMLHttpRequest` can be used to retrieve any type of data, not just XML.

If your communication needs to involve receiving event data or message data from a server, consider using [server-sent events](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events) through the `EventSource` interface. For full-duplex communication, [WebSockets](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API) may be a better choice.

## Constructor

- `XMLHttpRequest()`
  - : The constructor initializes an `XMLHttpRequest`. It must be called before any other method calls.

## Instance properties

_This interface also inherits properties of `XMLHttpRequestEventTarget` and of `EventTarget`._

- `XMLHttpRequest.readyState` (read-only)
  - : Returns a number representing the state of the request.
- `XMLHttpRequest.response` (read-only)
  - : Returns an `ArrayBuffer`, a `Blob`, a `Document`, a JavaScript object, or a string, depending on the value of `XMLHttpRequest.responseType`, that contains the response entity body.
- `XMLHttpRequest.responseText` (read-only)
  - : Returns a string that contains the response to the request as text, or `null` if the request was unsuccessful or has not yet been sent.
- `XMLHttpRequest.responseType`
  - : Specifies the type of the response.
- `XMLHttpRequest.responseURL` (read-only)
  - : Returns the serialized URL of the response or the empty string if the URL is null.
- `XMLHttpRequest.responseXML` (read-only)
  - : Returns a `Document` containing the response to the request, or `null` if the request was unsuccessful, has not yet been sent, or cannot be parsed as XML or HTML. Not available in [Web Workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API).
- `XMLHttpRequest.status` (read-only)
  - : Returns the [HTTP response status code](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Status) of the request.
- `XMLHttpRequest.statusText` (read-only)
  - : Returns a string containing the response string returned by the HTTP server. Unlike `XMLHttpRequest.status`, this includes the entire text of the response message (`"OK"`, for example).

    > [!NOTE]
    > According to the HTTP/2 specification 8.1.2.4, HTTP/2 does not define a way to carry the version or reason phrase that is included in an HTTP/1.1 status line.

- `XMLHttpRequest.timeout`
  - : The time in milliseconds a request can take before automatically being terminated.
- `XMLHttpRequest.upload` (read-only)
  - : A `XMLHttpRequestUpload` representing the upload process.
- `XMLHttpRequest.withCredentials`
  - : Returns `true` if cross-site `Access-Control` requests should be made using credentials such as cookies or authorization headers; otherwise `false`.

### Non-standard properties

- `XMLHttpRequest.mozAnon` (read-only) (not standard)
  - : A boolean. If true, the request will be sent without cookie and authentication headers.
- `XMLHttpRequest.mozSystem` (read-only) (not standard)
  - : A boolean. If true, the same origin policy will not be enforced on the request.

## Instance methods

- `XMLHttpRequest.abort()`
  - : Aborts the request if it has already been sent.
- `XMLHttpRequest.getAllResponseHeaders()`
  - : Returns all the response headers, separated by CRLF, as a string, or `null` if no response has been received.
- `XMLHttpRequest.getResponseHeader()`
  - : Returns the string containing the text of the specified header, or `null` if either the response has not yet been received or the header doesn't exist in the response.
- `XMLHttpRequest.open()`
  - : Initializes a request.
- `XMLHttpRequest.overrideMimeType()`
  - : Overrides the MIME type returned by the server.
- `XMLHttpRequest.send()`
  - : Sends the request. If the request is asynchronous (which is the default), this method returns as soon as the request is sent.
- `XMLHttpRequest.setAttributionReporting()`  (deprecated) (not standard)
  - : Indicates that you want the request's response to be able to register an attribution source or trigger event.
- `XMLHttpRequest.setPrivateToken()` (experimental)
  - : Adds [private state token](https://developer.mozilla.org/en-US/docs/Web/API/Private_State_Token_API/Using) information to an `XMLHttpRequest` call, to initiate private state token operations.
- `XMLHttpRequest.setRequestHeader()`
  - : Sets the value of an HTTP request header. You must call `setRequestHeader()` after `open()`, but before `send()`.

## Events

_This interface also inherits events of `XMLHttpRequestEventTarget`._

- `readystatechange`
  - : Fired whenever the `readyState` property changes.
    Also available via the `onreadystatechange` event handler property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XMLHttpRequest. Licence: CC BY-SA 2.5, code examples CC0.
