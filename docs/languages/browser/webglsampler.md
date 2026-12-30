# WebGLSampler

The **`WebGLSampler`** interface is part of the [WebGL 2](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) API and stores sampling parameters for `WebGLTexture` access inside of a shader.

When working with `WebGLSampler` objects, the following methods of the `WebGL2RenderingContext` are useful:

- `WebGL2RenderingContext.createSampler()`
- `WebGL2RenderingContext.deleteSampler()`
- `WebGL2RenderingContext.isSampler()`
- `WebGL2RenderingContext.bindSampler()`
- `WebGL2RenderingContext.getSamplerParameter()`

## Examples

### Creating a `WebGLSampler` object

in this example, `gl` must be a `WebGL2RenderingContext`. `WebGLSampler` objects are not available in WebGL 1.

```js
const sampler = gl.createSampler();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGLSampler. Licence: CC BY-SA 2.5, code examples CC0.
