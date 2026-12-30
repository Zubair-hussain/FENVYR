# DRAFT RELEASE NOTES: Introduction to Go 1.28

Go 1.28 makes everyday code cleaner and builds leaner. You can now drop
repetitive [composite literal types](#language) whenever Go can infer them.
[Builds are typically about 20% faster](#buildspeed) thanks to improved build
parallelism, less work when compiling generics, and other optimizations, while
[smarter build cache trimming](#build-cache-trimming) and roughly [20% smaller
object files](#buildspeed) cut disk usage—especially helpful when running many
agents in parallel or building inside constrained environments like sandboxes
and small VMs. On WebAssembly, a new [32-bit `wasip1/wasm32` port](#wasm)
improves host interoperability and cuts memory usage, while experimental support
for [WebAssembly stack switching](#wasm) produces smaller, faster binaries.

For faster production services with better diagnostics, the new [SIMD
APIs](#simd) unlock hardware vector speedups via a portable API that runs
everywhere and adapts to the host CPU, plus architecture-specific APIs for
direct access to the breadth of low-level instructions. Meanwhile, a new
[`sync.Counter`](#sync) avoids contention on heavily updated counters, and a new
[process memory profile](#procmem-profile) closes the gap between traditional
heap profiles and actual RAM footprint. HTTP servers can guard against oversized
inputs with a hardened [form-parsing API](#net-http), while clients get a
rewritten [`net/http.Transport` connection pool](#net-http) with consistent
limits across HTTP/1 and HTTP/2 and fewer redundant HTTP/2 connections.

Security gets stronger as Go [accelerates its transition to post-quantum
cryptography](/blog/go-256ecc-pqc),
adding [ML-DSA-44 verification for `sum.golang.org`](#go-command) and tightening
TLS defaults and controls around 256-bit ECC, alongside optimizations that speed
up ML-KEM, ML-DSA, and SHA-3. Go 1.28 also adds automatic [TLS certificate
revocation](#upki) checks.

Finally, Go 1.28 previews two major toolchain experiments. With
`GOEXPERIMENT=vetfiles`, package authors can ship [guardrails for their own
APIs](#vetfiles): custom static analyzers that `go test` runs automatically on
the package and any package that imports it, catching misuse without the need to
configure or run separate analyzer tools. With `GOEXPERIMENT=cgobindings`, you
can try [cgo without a C toolchain](#cgo), allowing Go packages to call into
precompiled C libraries with no C compiler needed at build time.

In addition to these highlights, the release includes many other improvements to
make Go faster, leaner, safer, and easier to use for humans and agents alike.

---
Source: The Go project, https://go.dev/doc/go1.28. Licence: BSD 3-Clause, text CC BY 4.0.
