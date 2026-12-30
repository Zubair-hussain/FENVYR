# Region Store

The analyzer "Store" represents the contents of memory regions. It is an opaque
functional data structure stored in each `ProgramState`; the only class that
can modify the store is its associated StoreManager.

Currently (Feb. 2013), the only StoreManager implementation being used is
`RegionStoreManager`. This store records bindings to memory regions using a
"base region + offset" key. (This allows `*p` and `p[0]` to map to the same
location, among other benefits.)

Regions are grouped into "clusters", which roughly correspond to "regions with
the same base region". This allows certain operations to be more efficient,
such as invalidation.

Regions that do not have a known offset use a special "symbolic" offset. These
keys store both the original region, and the "concrete offset region" -- the
last region whose offset is entirely concrete. (For example, in the expression
`foo.bar[1][i].baz`, the concrete offset region is the array `foo.bar[1]`,
since that has a known offset from the start of the top-level `foo` struct.)

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/developer-docs/RegionStore.html. Licence: Apache-2.0 with LLVM exceptions.
