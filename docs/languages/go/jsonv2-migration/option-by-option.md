# encoding/json/v2 Migration Guide: Option-by-option

If the application is complex or has a low risk tolerance, then you may need to take a slower, more careful approach.

As mentioned above, calling `Marshal` or `Unmarshal` with [DefaultOptionsV1](/pkg/encoding/json#DefaultOptionsV1) makes the call behave identically to `encoding/json`.
As a first step, migrate all calls to `encoding/json/v2` with `DefaultOptionsV1`.
This is a trivial and safe change; in fact, this is exactly how [`encoding/json` implements `Marshal` and `Unmarshal`](https://cs.opensource.google/go/go/+/refs/tags/go1.27rc2:src/encoding/json/v2_encode.go;l=184-186)!

Additional passed options override earlier options, so you can disable individual [v1 compatibility options](/pkg/encoding/json#DefaultOptionsV1).
For example, `json.Marshal(v, jsonv1.DefaultOptionsV1(), json.FormatNilSliceAsNull(false))` will behave like v1 except that `nil` slices format as empty arrays.

This provides a path to perform a slower migration rather than changing all behavior at once.
You could enable one option at a time to be very sure what is changing, or group similar options.
Alternatively, when troubleshooting these options provide a way to bisect down to the exact breaking behavior change, similar to the option detection we'll see in `jsonsplit` below.

---
Source: The Go project, https://go.dev/doc/jsonv2-migration. Licence: BSD 3-Clause, text CC BY 4.0.
