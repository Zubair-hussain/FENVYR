# WEBGL_debug_shaders extension

The **`WEBGL_debug_shaders`** extension is part of the [WebGL API](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API) and exposes a method to debug shaders from privileged contexts.

This extension is not directly available to websites as the way of how the shader is translated may uncover personally-identifiable information to the web page about the kind of graphics card in the user's computer.

WebGL extensions are available using the `WebGLRenderingContext.getExtension()` method.
For more information, see [Using WebGL extensions](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Using_Extensions).

> [!NOTE]
> Depending on the privacy settings of the browser, this extension might only be available to privileged contexts.
>
> This extension is available to both, `WebGL1` and `WebGL2` contexts.

## Instance methods

- `WEBGL_debug_shaders.getTranslatedShaderSource()`
  - : Returns the translated shader source.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WEBGL_debug_shaders. Licence: CC BY-SA 2.5, code examples CC0.
