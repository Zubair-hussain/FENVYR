# Net: Class: net.SocketAddress

### `new net.SocketAddress([options])`

* `options` {Object}
  * `address` {string} The network address as either an IPv4 or IPv6 string.
    **Default**: `'127.0.0.1'` if `family` is `'ipv4'`; `'::'` if `family` is
    `'ipv6'`.
  * `family` {string} One of either `'ipv4'` or `'ipv6'`.
    **Default**: `'ipv4'`.
  * `flowlabel` {number} An IPv6 flow-label used only if `family` is `'ipv6'`.
  * `port` {number} An IP port.

### `socketaddress.address`

* Type: {string}

### `socketaddress.family`

* Type: {string} Either `'ipv4'` or `'ipv6'`.

### `socketaddress.flowlabel`

* Type: {number}

### `socketaddress.port`

* Type: {number}

### `SocketAddress.parse(input)`

* `input` {string} An input string containing an IP address and optional port,
  e.g. `123.1.2.3:1234` or `[1::1]:1234`.
* Returns: {net.SocketAddress} Returns a `SocketAddress` if parsing was successful.
  Otherwise returns `undefined`.

---
Source: Node.js documentation, https://nodejs.org/api/net.html. Licence: MIT.
