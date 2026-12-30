# WebGL2RenderingContext: Sync objects

- `WebGL2RenderingContext.fenceSync()`
  - : Creates a new `WebGLSync` object and inserts it into the GL command stream.
- `WebGL2RenderingContext.isSync()`
  - : Returns `true` if the passed object is a valid `WebGLSync` object.
- `WebGL2RenderingContext.deleteSync()`
  - : Deletes a given `WebGLSync` object.
- `WebGL2RenderingContext.clientWaitSync()`
  - : Blocks and waits for a `WebGLSync` object to become signaled or a given timeout to be passed.
- `WebGL2RenderingContext.waitSync()`
  - : Returns immediately, but waits on the GL server until the given `WebGLSync` object is signaled.
- `WebGL2RenderingContext.getSyncParameter()`
  - : Returns parameter information of a `WebGLSync` object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGL2RenderingContext. Licence: CC BY-SA 2.5, code examples CC0.
