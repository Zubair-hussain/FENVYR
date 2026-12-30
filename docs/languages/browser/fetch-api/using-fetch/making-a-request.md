# Using the Fetch API: Making a request

To make a request, call `fetch()`, passing in:

1. a definition of the resource to fetch. This can be any one of:
   - a string containing the URL
   - an object, such as an instance of `URL`, which has a stringifier that produces a string containing the URL
   - a `Request` instance
2. optionally, an object containing options to configure the request.

In this section we'll look at some of the most commonly-used options. To read about all the options that can be given, see the [`fetch()`](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch) reference page.

### Setting the method

By default, `fetch()` makes a `GET` request, but you can use the `method` option to use a different [request method](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods):

```js
const response = await fetch("https://example.org/post", {
  method: "POST",
  // …
});
```

If the `mode` option is set to `no-cors`, then `method` must be one of `GET`, `POST` or `HEAD`.

### Setting a body

The request body is the payload of the request: it's the thing the client is sending to the server. You cannot include a body with `GET` or `HEAD` requests, but it's useful for requests that send content to the server, such as `POST` or `PUT` requests. For example, if you want to upload a file to the server, you might make a `POST` request and include the file as the request body.

To set a request body, pass it as the `body` option:

```js
const response = await fetch("https://example.org/post", {
  method: "POST",
  headers: {
    "Content-Type": "application/json",
  },
  body: JSON.stringify({ username: "example" }),
  // …
});
```

You can supply the body as an instance of any of the following types:

- a string
- `ArrayBuffer`
- `TypedArray`
- `DataView`
- `Blob`
- `File`
- `URLSearchParams`
- `FormData`
- `ReadableStream` (see [Streaming the request body](#streaming_the_request_body))

Other objects are converted to strings using their `toString()` method.

If you don't set a `Content-Type` header, the browser sets one for some body types:

- a string: `text/plain;charset=UTF-8`
- `URLSearchParams`: `application/x-www-form-urlencoded;charset=UTF-8`
- `FormData`: `multipart/form-data`, with a boundary string that separates the parts
- `Blob` or `File`: the object's `type`, if it has one

For other body types, such as an `ArrayBuffer` or a `ReadableStream`, the request has no `Content-Type` header unless you [set it yourself](#setting_headers). You should also set it if the default doesn't describe your data: for example, a JSON string is sent as `text/plain` unless you set the header to `application/json`.

For example, you can use a `URLSearchParams` object to send form data, and the browser sets the `Content-Type` header for you:

```js
const response = await fetch("https://example.org/post", {
  method: "POST",
  // Automatically converted to "username=example&password=password"
  body: new URLSearchParams({ username: "example", password: "password" }),
  // …
});
```

Note that just like response bodies, request bodies are streams, and making the request reads the stream, so if a request contains a body, you can't make it twice:

```js
const request = new Request("https://example.org/post", {
  method: "POST",
  body: JSON.stringify({ username: "example" }),
});

const response1 = await fetch(request);
console.log(response1.status);

// Will throw: "Body has already been consumed."
const response2 = await fetch(request);
console.log(response2.status);
```

Instead, you would need to `create a clone` of the request before sending it:

```js
const request1 = new Request("https://example.org/post", {
  method: "POST",
  body: JSON.stringify({ username: "example" }),
});

const request2 = request1.clone();

const response1 = await fetch(request1);
console.log(response1.status);

const response2 = await fetch(request2);
console.log(response2.status);
```

See [Locked and disturbed streams](#locked_and_disturbed_streams) for more information.

### Streaming the request body

For most body types, such as a string or a `Blob`, all of the data exists before the request starts. If you pass a `ReadableStream` as the body instead, your code can supply the data a chunk at a time while the request is being sent. This means you can start sending data before you have all of it, and you don't have to hold the whole body in memory.

To stream a request body, you must set the [`duplex`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#duplex) option to `"half"`. Half duplex means that the browser sends the whole request before it starts processing the response. If you don't set `duplex`, `fetch()` rejects with a `TypeError`.

Each chunk that the stream produces must be a `Uint8Array`. If the stream produces anything else, the browser stops sending the request and `fetch()` rejects with a `TypeError`. To send text, you can first pass the stream through a `TextEncoderStream`, which converts strings into `Uint8Array` chunks.

In the following example, the `uploadCompressed()` function compresses a `File` while uploading it. The file's `stream()` method returns a stream of its contents, and `ReadableStream.pipeThrough()` passes that stream through a `CompressionStream`. Each chunk is compressed and sent while the rest of the file is still being read, so the compressed file is never held in memory all at once.

```js
async function uploadCompressed(file) {
  const response = await fetch("https://example.org/upload", {
    method: "POST",
    headers: {
      "Content-Type": "application/gzip",
    },
    body: file.stream().pipeThrough(new CompressionStream("gzip")),
    duplex: "half",
  });
  if (!response.ok) {
    throw new Error(`Response status: ${response.status}`);
  }
}
```

Streamed request bodies have some restrictions:

- The request must be sent over HTTP/2 or HTTP/3. If the server supports only HTTP/1.x, `fetch()` rejects with a `TypeError`. Browsers use HTTP/2 and HTTP/3 only for HTTPS URLs, so streaming doesn't work over plain HTTP.
- A stream can be read only once, so the browser can't send a streamed body a second time. This means that if the server responds with a redirect and the [`redirect`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#redirect) option is `follow` (the default), `fetch()` rejects with a `TypeError`. The only exception is a `303 See Other` redirect, which the browser follows with a `GET` request that has no body.
- The [`mode`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#mode) option can't be `no-cors`. A cross-origin request with a streamed body is always sent with a CORS preflight request, so the server must accept the preflight before the browser sends the body.
- The [`keepalive`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#keepalive) option can't be `true`.

### Setting headers

Request headers give the server information about the request: for example, in a `POST` request, the `Content-Type` header tells the server the format of the request's body.

To set request headers, assign them to the `headers` option.

You can pass an object literal here containing `header-name: header-value` properties:

```js
const response = await fetch("https://example.org/post", {
  method: "POST",
  headers: {
    "Content-Type": "application/json",
  },
  body: JSON.stringify({ username: "example" }),
  // …
});
```

Alternatively, you can construct a `Headers` object, add headers to that object using `Headers.append()`, then assign the `Headers` object to the `headers` option:

```js
const myHeaders = new Headers();
myHeaders.append("Content-Type", "application/json");

const response = await fetch("https://example.org/post", {
  method: "POST",
  headers: myHeaders,
  body: JSON.stringify({ username: "example" }),
  // …
});
```

Compared to using plain objects, the `Headers` object provides some additional input sanitization. For example, it normalizes header names to lowercase, strips leading and trailing whitespace from header values, and prevents certain headers from being set. Many headers are set automatically by the browser and can't be set by a script: these are called Forbidden request headers. If the `mode` option is set to `no-cors`, then the set of permitted headers is further restricted.

### Sending data in a GET request

`GET` requests don't have a body, but you can still send data to the server by appending it to the URL as a query string. This is a common way to send form data to the server. You can do this by using `URLSearchParams` to encode the data, and then appending it to the URL:

```js
const params = new URLSearchParams();
params.append("username", "example");

// GET request sent to https://example.org/login?username=example
const response = await fetch(`https://example.org/login?${params}`);
```

### Making cross-origin requests

Whether a request can be made cross-origin or not is determined by the value of the `RequestInit` option. This may take one of three values: `cors`, `same-origin`, or `no-cors`.

- For fetch requests the default value of `mode` is `cors`, meaning that if the request is cross-origin then it will use the [Cross-Origin Resource Sharing (CORS)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) mechanism. This means that:
  - if the request is a [simple request](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS#simple_requests), then the request will always be sent, but the server must respond with the correct `Access-Control-Allow-Origin` header or the browser will not share the response with the caller.
  - if the request is not a simple request, then the browser will send a [preflighted request](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS#preflighted_requests) to check that the server understands CORS and allows the request, and the real request will not be sent unless the server responds to the preflighted request with the appropriate CORS headers.

- Setting `mode` to `same-origin` disallows cross-origin requests completely.

- Setting `mode` to `no-cors` disables CORS for cross-origin requests. This restricts the headers that may be set, and restricts methods to GET, HEAD, and POST. The response is _opaque_, meaning that its headers and body are not available to JavaScript. Most of the time a website should not use `no-cors`: the main application of it is for certain service worker use cases.

See the reference documentation for `RequestInit` for more details.

### Including credentials

In the context of the Fetch API, a credential is an extra piece of data sent along with the request that the server may use to authenticate the user. All the following items are considered to be credentials:

- HTTP cookies
- TLS client certificates
- The `Authorization` and `Proxy-Authorization` headers.

By default, credentials are only included in same-origin requests. To customize this behavior, as well as to control whether the browser respects any **`Set-Cookie`** response headers, set the [`credentials`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#credentials) option, which can take one of the following three values:

- `omit`: never send credentials in the request or include credentials in the response.
- `same-origin` (the default): only send and include credentials for same-origin requests.
- `include`: always include credentials, even cross-origin.

Note that if a cookie's [`SameSite`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Set-Cookie#samesitesamesite-value) attribute is set to `Strict` or `Lax`, then the cookie will not be sent cross-site, even if `credentials` is set to `include`.

Including credentials in cross-origin requests can make a site vulnerable to CSRF attacks, so even if `credentials` is set to `include`, the server must also agree to their inclusion by including the `Access-Control-Allow-Credentials` header in its response. Additionally, in this situation the server must explicitly specify the client's origin in the `Access-Control-Allow-Origin` response header (that is, `*` is not allowed).

This means that if `credentials` is set to `include` and the request is cross-origin, then:

- If the request is a [simple request](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS#simple_requests), then the request will be sent with credentials, but the server must set the `Access-Control-Allow-Credentials` and `Access-Control-Allow-Origin` response headers, or the browser will return a network error to the caller. If the server does set the correct headers, then the response, including credentials, will be delivered to the caller.

- If the request is not a simple request, then the browser will send a [preflighted request](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS#preflighted_requests) without credentials, and the server must set the `Access-Control-Allow-Credentials` and `Access-Control-Allow-Origin` response headers, or the browser will return a network error to the caller. If the server does set the correct headers, then the browser will follow up with the real request, including credentials, and will deliver the real response, including credentials, to the caller.

### Creating a `Request` object

The `Request()` constructor takes the same arguments as `fetch()` itself. This means that instead of passing options into `fetch()`, you can pass the same options to the `Request()` constructor, and then pass that object to `fetch()`.

For example, we can make a POST request by passing options into `fetch()` using code like this:

```js
const myHeaders = new Headers();
myHeaders.append("Content-Type", "application/json");

const response = await fetch("https://example.org/post", {
  method: "POST",
  body: JSON.stringify({ username: "example" }),
  headers: myHeaders,
});
```

However, we could rewrite this to pass the same arguments to the `Request()` constructor:

```js
const myHeaders = new Headers();
myHeaders.append("Content-Type", "application/json");

const myRequest = new Request("https://example.org/post", {
  method: "POST",
  body: JSON.stringify({ username: "example" }),
  headers: myHeaders,
});

const response = await fetch(myRequest);
```

This also means that you can create a request from another request, while changing some of its properties using the second argument:

```js
async function post(request) {
  try {
    const response = await fetch(request);
    const result = await response.json();
    console.log("Success:", result);
  } catch (error) {
    console.error("Error:", error);
  }
}

const request1 = new Request("https://example.org/post", {
  method: "POST",
  headers: {
    "Content-Type": "application/json",
  },
  body: JSON.stringify({ username: "example1" }),
});

const request2 = new Request(request1, {
  body: JSON.stringify({ username: "example2" }),
});

post(request1);
post(request2);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Fetch_API/Using_Fetch. Licence: CC BY-SA 2.5, code examples CC0.
