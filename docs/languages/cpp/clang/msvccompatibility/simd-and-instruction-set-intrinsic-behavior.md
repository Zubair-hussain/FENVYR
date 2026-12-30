# MSVC compatibility: SIMD and instruction set intrinsic behavior

Clang follows the GCC model for intrinsics and not the MSVC model.
There are currently no plans to support the MSVC model.

MSVC intrinsics always emit the machine instruction the intrinsic models regardless of the compile time options specified.
For example `__popcnt` always emits the x86 popcnt instruction even if the compiler does not have the option enabled to emit popcnt on its own volition.

There are two common cases where code that compiles with MSVC will need reworking to build on clang.
Assume the examples are only built with `-msse2` so we do not have the intrinsics at compile time.

```c++
unsigned PopCnt(unsigned v) {
  if (HavePopCnt)
    return __popcnt(v);
  else
    return GenericPopCnt(v);
}
```

```c++
__m128 dot4_sse3(__m128 v0, __m128 v1) {
  __m128 r = _mm_mul_ps(v0, v1);
  r = _mm_hadd_ps(r, r);
  r = _mm_hadd_ps(r, r);
  return r;
}
```

Clang expects that either you have compile time support for the target features, `-msse3` and `-mpopcnt`, you mark the function with the expected target feature or use runtime detection with an indirect call.

```c++
__attribute__((__target__("sse3"))) __m128 dot4_sse3(__m128 v0, __m128 v1) {
  __m128 r = _mm_mul_ps(v0, v1);
  r = _mm_hadd_ps(r, r);
  r = _mm_hadd_ps(r, r);
  return r;
}
```

The SSE3 dot product can be easily fixed by either building the translation unit with SSE3 support or using `__target__` to compile that specific function with SSE3 support.

```c++
unsigned PopCnt(unsigned v) {
  if (HavePopCnt)
    return __popcnt(v);
  else
    return GenericPopCnt(v);
}
```

The above `PopCnt` example must be changed to work with clang. If we mark the function with `__target__("popcnt")` then the compiler is free to emit popcnt at will which we do not want. While this isn't a concern in our small example it is a concern in larger functions with surrounding code around the intrinsics. Similar reasoning for compiling the translation unit with `-mpopcnt`.
We must split each branch into its own function that can be called indirectly instead of using the intrinsic directly.

```c++
__attribute__((__target__("popcnt"))) unsigned hwPopCnt(unsigned v) { return __popcnt(v); }
unsigned (*PopCnt)(unsigned) = HavePopCnt ? hwPopCnt : GenericPopCnt;
```

```c++
__attribute__((__target__("popcnt"))) unsigned hwPopCnt(unsigned v) { return __popcnt(v); }
unsigned PopCnt(unsigned v) {
  if (HavePopCnt)
    return hwPopCnt(v);
  else
    return GenericPopCnt(v);
}
```

In the above example `hwPopCnt` will not be inlined into `PopCnt` since `PopCnt` doesn't have the popcnt target feature.
With a larger function that does real work the function call overhead is negligible. However in our popcnt example there is the function call
overhead. There is no analog for this specific MSVC behavior in clang.

For clang we effectively have to create the dispatch function ourselves to each specific implementation.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MSVCCompatibility.html. Licence: Apache-2.0 with LLVM exceptions.
