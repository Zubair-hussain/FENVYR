# Util: util.getSystemErrorMessage(err)

* `err` {number}
* Returns: {string}

Returns the string message for a numeric error code that comes from a Node.js
API.
The mapping between error codes and string messages is platform-dependent.

```js
fs.access('file/that/does/not/exist', (err) => {
  const message = util.getSystemErrorMessage(err.errno);
  console.error(message);  // No such file or directory
});
```

---
Source: Node.js documentation, https://nodejs.org/api/util.html. Licence: MIT.
