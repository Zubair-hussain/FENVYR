# encoding/json/v2 Migration Guide: Why migrate?

First things first: you don't have to!
The `encoding/json` package will never go away.
It is covered by the Go 1 compatibility promise, so packages using `encoding/json` will continue working indefinitely.

In addition, `encoding/json` and `encoding/json/v2` are compatible with each other.
For example, if a type implements custom marshaling behavior with [`encoding/json/v2.MarshalerTo`](/pkg/encoding/json/v2#MarshalerTo), the callers marshaling this type through [`encoding/json.Marshal`](/pkg/encoding/json#Marshal) will still go through the custom marshaler.
Similarly, new `json` struct tags introduced in Go 1.27 alongside `encoding/json/v2` are also supported by `encoding/json`.

Though you are not required to migrate, there are several good reasons to do so:

First, the new API is easier to use.
For example, easily marshal to an [`io.Writer`](/pkg/io#Writer) with [`encoding/json/v2.MarshalWrite`](/pkg/encoding/json/v2#MarshalWrite), rather than needing an [`encoding/json.Encoder`](/pkg/encoding/json#Encoder).
[`encoding/json/v2.Marshalers`](/pkg/encoding/json/v2#Marshalers) allows overriding the marshal behavior of specific types, even if you do not control those types.
[`encoding/json/v2.MatchCaseInsenstiveNames`](/pkg/encoding/json/v2#MatchCaseInsenstiveNames) allows control over the case sensitivity of matching JSON object member names to Go struct fields.

While these improvements are nice, the best reason to migrate is that the v2 package chooses stricter, more interoperable defaults than v1. The [`encoding/json` documentation](/pkg/encoding/json#hdr-Migrating_to_v2) contains the complete set of differences, but some highlights include:

* In v1, bytes of invalid UTF-8 within a string are silently replaced with the Unicode replacement character. In contrast, in v2 the presence of invalid UTF-8 results in an error.
* In v1, a JSON object with duplicate names is permitted. In contrast, in v2 a JSON object with duplicate names results in an error.
* In v1, a nil Go slice or Go map is marshaled as a JSON null. In contrast, v2 marshals a nil Go slice or Go map as an empty JSON array or JSON object, respectively.
* In v1, errors are never reported at runtime for Go struct types that have some form of structural error (e.g., a malformed field tag). In contrast, v2 reports a runtime error for Go types that are invalid as they relate to JSON serialization.

These changes are designed to make `encoding/json/v2` more interoperable with the wider JSON ecosystem, less surprising, and less error-prone.
But they are not backwards compatible; some applications may depend on the v1 behavior.
Therefore, migration to v2 must involve careful testing to ensure compatibility.

---
Source: The Go project, https://go.dev/doc/jsonv2-migration. Licence: BSD 3-Clause, text CC BY 4.0.
