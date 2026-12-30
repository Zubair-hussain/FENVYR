# Net: net.isIPv6(input)

* `input` {string}
* Returns: {boolean}

Returns `true` if `input` is an IPv6 address, including an IPv4-mapped IPv6 address.
Otherwise, returns `false`.

```js
net.isIPv6('::1'); // returns true
net.isIPv6('::ffff:127.0.0.1'); // returns true
net.isIPv6('fhqwhgads'); // returns false
```

---
Source: Node.js documentation, https://nodejs.org/api/net.html. Licence: MIT.
