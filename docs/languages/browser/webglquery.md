# WebGLQuery

The **`WebGLQuery`** interface is part of the [WebGL 2](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) API and provides ways to asynchronously query for information. By default, occlusion queries and primitive queries are available.

Another kind of queries are disjoint timer queries, which allow you to measure performance and profiling of your GPU. Disjoint timer queries are available with the `EXT_disjoint_timer_query` extension only.

When working with `WebGLQuery` objects, the following methods of the `WebGL2RenderingContext` are useful:

- `WebGL2RenderingContext.createQuery()`
- `WebGL2RenderingContext.deleteQuery()`
- `WebGL2RenderingContext.isQuery()`
- `WebGL2RenderingContext.beginQuery()`
- `WebGL2RenderingContext.endQuery()`
- `WebGL2RenderingContext.getQuery()`
- `WebGL2RenderingContext.getQueryParameter()`

## Examples

### Creating a `WebGLQuery` object

in this example, `gl` must be a `WebGL2RenderingContext`. `WebGLQuery` objects are not available in WebGL 1.

```js
const query = gl.createQuery();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLQuery. Licence: CC BY-SA 2.5, code examples CC0.
