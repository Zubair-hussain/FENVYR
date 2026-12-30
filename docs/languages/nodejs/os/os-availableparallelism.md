# OS: os.availableParallelism()

* Returns: {integer}

Returns an estimate of the default amount of parallelism a program should use.
Always returns a value greater than zero.

This function is a small wrapper about libuv's [`uv_available_parallelism()`][].

---
Source: Node.js documentation, https://nodejs.org/api/os.html. Licence: MIT.
