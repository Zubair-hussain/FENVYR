# Net: net/promises API

> Stability: 1 - Experimental

The `net/promises` API provides a set of `net` functions that return `Promise`
objects rather than relying on events. The API is accessible via
`require('node:net').promises` or `require('node:net/promises')`.

### `netPromises.connect(options)`

### `netPromises.connect(path)`

### `netPromises.connect(port[, host])`

* `options` {Object} Accepts the same arguments as [`net.connect()`][]. May
  include a `signal` {AbortSignal} that can be used to abort an in-progress
  connection attempt.
* Returns: {Promise} Fulfills with a connected [`net.Socket`][].

A promise-based alternative to [`net.connect()`][]. The returned promise is
fulfilled with the socket once its [`'connect'`][] event fires, and is rejected
if the connection fails or the `signal` is aborted. When the promise rejects,
the underlying socket is destroyed.

This API is named for the action it performs and awaits — connecting — to
parallel [`netPromises.listen()`][]. It is not named `createConnection()`,
because that name belongs to the socket-factory taxonomy of the callback API,
which has no counterpart here.

```mjs
import { connect } from 'node:net/promises';

const socket = await connect({ port: 8124 });
socket.write('hello world!');
socket.end();
```

### `netPromises.listen([options])`

* `options` {Object} Accepts the same options as [`net.createServer()`][] and
  [`server.listen()`][], plus:
  * `connectionListener` {Function} Automatically set as a listener for the
    [`'connection'`][] event.
  * `signal` {AbortSignal} An `AbortSignal` that may be used to abort the
    server. Aborting before the server is listening rejects the returned
    promise with an `AbortError`; aborting at any later point closes the
    server, matching the `signal` option of [`server.listen()`][].
* Returns: {Promise} Fulfills with a listening [`net.Server`][].

Creates a [`net.Server`][] and begins listening. The returned promise is
fulfilled with the server once its [`'listening'`][] event fires, and is
rejected if the server fails to bind or the `signal` is aborted before it is
listening. When the promise rejects, the server is closed.

The resolved server is async iterable, so incoming connections can be consumed
with `for await...of` (see `server[Symbol.asyncIterator]()`).

```mjs
import { listen } from 'node:net/promises';

const server = await listen({ port: 8124 });
console.log('listening on', server.address().port);
```

[IPC]: #ipc-support
[Identifying paths for IPC connections]: #identifying-paths-for-ipc-connections
[RFC 8305]: https://www.rfc-editor.org/rfc/rfc8305.txt
[Readable Stream]: stream.md#class-streamreadable
[Transferring TCP handles to other threads]: #transferring-tcp-handles-to-other-threads
[`'close'`]: #event-close
[`'connect'`]: #event-connect
[`'connection'`]: #event-connection
[`'data'`]: #event-data
[`'drain'`]: #event-drain
[`'end'`]: #event-end
[`'error'`]: #event-error_1
[`'listening'`]: #event-listening
[`'timeout'`]: #event-timeout
[`BoundSocket`]: #class-netboundsocket
[`ERR_INVALID_ARG_VALUE`]: errors.md#err_invalid_arg_value
[`ERR_SOCKET_HANDLE_ADOPTED`]: errors.md#err_socket_handle_adopted
[`EventEmitter`]: events.md#class-eventemitter
[`child_process.fork()`]: child_process.md#child_processforkmodulepath-args-options
[`dns.lookup()`]: dns.md#dnslookuphostname-options-callback
[`dns.lookup()` hints]: dns.md#supported-getaddrinfo-flags
[`net.Server`]: #class-netserver
[`net.Socket`]: #class-netsocket
[`net.connect()`]: #netconnect
[`net.connect(options)`]: #netconnectoptions-connectlistener
[`net.connect(path)`]: #netconnectpath-connectlistener
[`net.connect(port, host)`]: #netconnectport-host-connectlistener
[`net.createConnection()`]: #netcreateconnection
[`net.createConnection(options)`]: #netcreateconnectionoptions-connectlistener
[`net.createConnection(path)`]: #netcreateconnectionpath-connectlistener
[`net.createConnection(port, host)`]: #netcreateconnectionport-host-connectlistener
[`net.createServer()`]: #netcreateserveroptions-connectionlistener
[`net.getDefaultAutoSelectFamily()`]: #netgetdefaultautoselectfamily
[`net.getDefaultAutoSelectFamilyAttemptTimeout()`]: #netgetdefaultautoselectfamilyattempttimeout
[`netPromises.listen()`]: #netpromiseslistenoptions
[`new net.Socket(options)`]: #new-netsocketoptions
[`readable.setEncoding()`]: stream.md#readablesetencodingencoding
[`server.address()`]: #serveraddress
[`server.close()`]: #serverclosecallback
[`server.dropMaxConnection`]: #serverdropmaxconnection
[`server.listen()`]: #serverlisten
[`server.listen(handle)`]: #serverlistenhandle-backlog-callback
[`server.listen(options)`]: #serverlistenoptions-callback
[`server.listen(path)`]: #serverlistenpath-backlog-callback
[`server.listen(port)`]: #serverlistenport-host-backlog-callback
[`server.maxConnections`]: #servermaxconnections
[`socket(7)`]: https://man7.org/linux/man-pages/man7/socket.7.html
[`socket.connect()`]: #socketconnect
[`socket.connect(options)`]: #socketconnectoptions-connectlistener
[`socket.connect(path)`]: #socketconnectpath-connectlistener
[`socket.connect(port)`]: #socketconnectport-host-connectlistener
[`socket.connecting`]: #socketconnecting
[`socket.destroy()`]: #socketdestroyerror
[`socket.end()`]: #socketenddata-encoding-callback
[`socket.localAddress`]: #socketlocaladdress
[`socket.pause()`]: #socketpause
[`socket.remoteFamily`]: #socketremotefamily
[`socket.remotePort`]: #socketremoteport
[`socket.resume()`]: #socketresume
[`socket.setEncoding()`]: #socketsetencodingencoding
[`socket.setKeepAlive()`]: #socketsetkeepalive
[`socket.setKeepAlive(enable)`]: #socketsetkeepaliveenable-initialdelay-interval-count
[`socket.setKeepAlive(options)`]: #socketsetkeepaliveoptions
[`socket.setTimeout()`]: #socketsettimeouttimeout-callback
[`socket.setTimeout(timeout)`]: #socketsettimeouttimeout-callback
[`stream.getDefaultHighWaterMark()`]: stream.md#streamgetdefaulthighwatermarkobjectmode
[`subprocess.send()`]: child_process.md#subprocesssendmessage-sendhandle-options-callback
[`worker_threads`]: worker_threads.md
[`writable.destroy()`]: stream.md#writabledestroyerror
[`writable.destroyed`]: stream.md#writabledestroyed
[`writable.end()`]: stream.md#writableendchunk-encoding-callback
[`writable.writableLength`]: stream.md#writablewritablelength
[dot-decimal notation]: https://en.wikipedia.org/wiki/Dot-decimal_notation
[half-closed]: https://tools.ietf.org/html/rfc1122
[stream_writable_write]: stream.md#writablewritechunk-encoding-callback
[unspecified IPv4 address]: https://en.wikipedia.org/wiki/0.0.0.0
[unspecified IPv6 address]: https://en.wikipedia.org/wiki/IPv6_address#Unspecified_address

---
Source: Node.js documentation, https://nodejs.org/api/net.html. Licence: MIT.
