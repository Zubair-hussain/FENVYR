# Node-API: libuv event loop

Node-API provides a function for getting the current event loop associated with
a specific `napi_env`.

### `napi_get_uv_event_loop`

```c
NAPI_EXTERN napi_status napi_get_uv_event_loop(node_api_basic_env env,
                                               struct uv_loop_s** loop);
```

* `[in] env`: The environment that the API is invoked under.
* `[out] loop`: The current libuv loop instance.

Note: While libuv only [guarantees ABI stability](https://github.com/libuv/libuv?tab=readme-ov-file#versioning)
in a major version, its use may result in an addon that does not work across
Node.js major versions.

[ThreadSafeFunction](#asynchronous-thread-safe-function-calls)
is an ABI-stable alternative for many use cases to calling into the
JavaScript thread from another thread.

---
Source: Node.js documentation, https://nodejs.org/api/n-api.html. Licence: MIT.
