# Zlib: Class: ZstdOptions

> Stability: 1 - Experimental

Each Zstd-based class takes an `options` object. All options are optional.

* `flush` {integer} **Default:** `zlib.constants.ZSTD_e_continue`
* `finishFlush` {integer} **Default:** `zlib.constants.ZSTD_e_end`
* `chunkSize` {integer} **Default:** `16 * 1024`
* `params` {Object} Key-value object containing indexed [Zstd parameters][].
* `pledgedSrcSize` {number} Expected total size of the uncompressed input. It
  must be a non-negative safe integer and must match the input size when
  compression finishes. Only applicable to Zstd compressors.
* `maxOutputLength` {integer} Limits output size when using
  [convenience methods][]. On streaming instances created via
  `zlib.create*Decompress()`, this option bounds per-chunk internal buffer
  growth rather than cumulative stream output. **Default:**
  [`buffer.kMaxLength`][]
* `info` {boolean} If `true`, returns an object with `buffer` and `engine`. **Default:** `false`
* `dictionary` {Buffer|TypedArray|DataView|ArrayBuffer} Optional dictionary used
  to improve compression efficiency when compressing or decompressing data that
  shares common patterns with the dictionary.
* `rejectGarbageAfterEnd` {boolean} If `true`, decompression fails when
  input remains after a complete sequence of Zstd frames. **Default:** `false`

For example:

```js
const stream = zlib.createZstdCompress({
  chunkSize: 32 * 1024,
  params: {
    [zlib.constants.ZSTD_c_compressionLevel]: 10,
    [zlib.constants.ZSTD_c_checksumFlag]: 1,
  },
});
```

---
Source: Node.js documentation, https://nodejs.org/api/zlib.html. Licence: MIT.
