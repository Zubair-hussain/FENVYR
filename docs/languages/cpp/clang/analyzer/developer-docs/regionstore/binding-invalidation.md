# Region Store: Binding Invalidation

Supporting both concrete and symbolic offsets makes things a bit tricky. Here's
an example:

```cpp
foo[0] = 0;
foo[1] = 1;
foo[i] = i;
```

After the third assignment, nothing can be said about the value of `foo[0]`,
because `foo[i]` may have overwritten it! Thus, *binding to a region with a
symbolic offset invalidates the entire concrete offset region.* We know
`foo[i]` is somewhere within `foo`, so we don't have to invalidate
anything else, but we do have to be conservative about all other bindings within
`foo`.

Continuing the example:

```cpp
foo[i] = i;
foo[0] = 0;
```

After this latest assignment, nothing can be said about the value of `foo[i]`,
because `foo[0]` may have overwritten it! *Binding to a region R with a
concrete offset invalidates any symbolic offset bindings whose concrete offset
region is a super-region **or** sub-region of R.* All we know about `foo[i]`
is that it is somewhere within `foo`, so changing *anything* within `foo`
might change `foo[i]`, and changing *all* of `foo` (or its base region) will
*definitely* change `foo[i]`.

This logic could be improved by using the current constraints on `i`, at the
cost of speed. The latter case could also be improved by matching region kinds,
i.e. changing `foo[0].a` is unlikely to affect `foo[i].b`, no matter what
`i` is.

For more detail, read through `RegionStoreManager::removeSubRegionBindings` in
RegionStore.cpp.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/developer-docs/RegionStore.html. Licence: Apache-2.0 with LLVM exceptions.
