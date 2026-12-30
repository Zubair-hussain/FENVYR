# WebGL: 2D and 3D graphics for the web: Reference

### Standard interfaces

- `WebGLRenderingContext`
- `WebGL2RenderingContext`
- `WebGLActiveInfo`
- `WebGLBuffer`
- `WebGLContextEvent`
- `WebGLFramebuffer`
- `WebGLObject` (experimental)
- `WebGLProgram`
- `WebGLQuery`
- `WebGLRenderbuffer`
- `WebGLSampler`
- `WebGLShader`
- `WebGLShaderPrecisionFormat`
- `WebGLSync`
- `WebGLTexture`
- `WebGLTransformFeedback`
- `WebGLUniformLocation`
- `WebGLVertexArrayObject`

### Extensions

- `ANGLE_instanced_arrays`
- `EXT_blend_minmax`
- `EXT_color_buffer_float`
- `EXT_color_buffer_half_float`
- `EXT_disjoint_timer_query`
- `EXT_float_blend`
- `EXT_frag_depth`
- `EXT_polygon_offset_clamp`
- `EXT_shader_texture_lod`
- `EXT_sRGB`
- `EXT_texture_compression_bptc`
- `EXT_texture_compression_rgtc`
- `EXT_texture_filter_anisotropic`
- `EXT_texture_norm16`
- `KHR_parallel_shader_compile`
- `OES_draw_buffers_indexed`
- `OES_element_index_uint`
- `OES_fbo_render_mipmap`
- `OES_standard_derivatives`
- `OES_texture_float`
- `OES_texture_float_linear`
- `OES_texture_half_float`
- `OES_texture_half_float_linear`
- `OES_vertex_array_object`
- `OVR_multiview2`
- `WEBGL_color_buffer_float`
- `WEBGL_compressed_texture_astc`
- `WEBGL_compressed_texture_etc`
- `WEBGL_compressed_texture_etc1`
- `WEBGL_compressed_texture_pvrtc`
- `WEBGL_compressed_texture_s3tc`
- `WEBGL_compressed_texture_s3tc_srgb`
- `WEBGL_debug_renderer_info`
- `WEBGL_debug_shaders`
- `WEBGL_depth_texture`
- `WEBGL_draw_buffers`
- `WEBGL_lose_context`
- `WEBGL_multi_draw`

### Events

- `webglcontextlost`
- `webglcontextrestored`
- `webglcontextcreationerror`

### Constants and types

- [WebGL constants](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Constants)
- [WebGL types](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Types)

### WebGL 2

WebGL 2 is a major update to WebGL which is provided through the `WebGL2RenderingContext` interface. It is based on OpenGL ES 3.0 and new features include:

- [3D textures](https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext/texImage3D),
- [Sampler objects](https://developer.mozilla.org/en-US/docs/Web/API/WebGLSampler),
- [Uniform Buffer objects](https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext#uniform_buffer_objects),
- [Sync objects](https://developer.mozilla.org/en-US/docs/Web/API/WebGLSync),
- [Query objects](https://developer.mozilla.org/en-US/docs/Web/API/WebGLQuery),
- [Transform Feedback objects](https://developer.mozilla.org/en-US/docs/Web/API/WebGLTransformFeedback),
- Promoted extensions that are now core to WebGL 2: [Vertex Array objects](https://developer.mozilla.org/en-US/docs/Web/API/WebGLVertexArrayObject), [instancing](https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext/drawArraysInstanced), [multiple render targets](https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext/drawBuffers), [fragment depth](https://developer.mozilla.org/en-US/docs/Web/API/EXT_frag_depth).

See also the blog post ["WebGL 2 lands in Firefox"](https://hacks.mozilla.org/2017/01/webgl-2-lands-in-firefox/) and [webglsamples.org/WebGL2Samples](https://webglsamples.org/WebGL2Samples/) for a few demos.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebGL_API. Licence: CC BY-SA 2.5, code examples CC0.
