# Clang Language Extensions: Vectors and Extended Vectors

Supports the GCC, OpenCL, AltiVec, NEON, SVE and RVV vector extensions.

OpenCL vector types are created using the `ext_vector_type` attribute. It
supports the `V.xyzw` syntax and other tidbits as seen in OpenCL. An example
is:

```c++
typedef float float4 __attribute__((ext_vector_type(4)));
typedef float float2 __attribute__((ext_vector_type(2)));

float4 foo(float2 a, float2 b) {
  float4 c;
  c.xz = a;
  c.yw = b;
  return c;
}
```

Query for this feature with `__has_attribute(ext_vector_type)`.

Giving `-maltivec` option to clang enables support for AltiVec vector syntax
and functions. For example:

```c++
vector float foo(vector int a) {
  vector int b;
  b = vec_add(a, a) + a;
  return (vector float)b;
}
```

NEON vector types are created using `neon_vector_type` and
`neon_polyvector_type` attributes. For example:

```c++
typedef __attribute__((neon_vector_type(8))) int8_t int8x8_t;
typedef __attribute__((neon_polyvector_type(16))) poly8_t poly8x16_t;

int8x8_t foo(int8x8_t a) {
  int8x8_t v;
  v = a;
  return v;
}
```

GCC vector types are created using the `vector_size(N)` attribute. The
argument `N` specifies the number of bytes that will be allocated for an
object of this type. The size has to be a multiple of the size of the vector
element type. For example:

```c++
// OK: This declares a vector type with four 'int' elements
typedef int int4 __attribute__((vector_size(4 * sizeof(int))));

// ERROR: '11' is not a multiple of sizeof(int)
typedef int int_impossible __attribute__((vector_size(11)));

int4 foo(int4 a) {
  int4 v;
  v = a;
  return v;
}
```

### Boolean Vectors

Clang also supports the `ext_vector_type` attribute with boolean element types in
C and C++. For example:

```c++
// legal for Clang, error for GCC:
typedef bool bool4 __attribute__((ext_vector_type(4)));
// Objects of bool4 type hold 8 bits, sizeof(bool4) == 1

bool4 foo(bool4 a) {
  bool4 v;
  v = a;
  return v;
}
```

Boolean vectors are a Clang extension of the ext vector type. Boolean vectors
are intended, though not guaranteed, to map to vector mask registers. The size
parameter of a boolean vector type is the number of bits in the vector. The
boolean vector is dense and each bit in the boolean vector is one vector
element. Query for this feature with `__has_feature(ext_vector_type_boolean)`.

The semantics of boolean vectors borrows from C bit-fields with the following
differences:

- Distinct boolean vectors are always distinct memory objects (there is no
  packing).
- Only the operators `?:`, `!`, `~`, `|`, `&`, `^` and comparison are allowed on
  boolean vectors.
- Casting a scalar bool value to a boolean vector type means broadcasting the
  scalar value onto all lanes (same as general ext_vector_type).

The size and alignment are both the number of bits rounded up to the next power
of two, but the alignment is at most the maximum vector alignment of the
target.

A boolean vector can be used in a ternary `?:` operator to select vector
elements of a different type.

```c++
typedef int int4 __attribute__((ext_vector_type(4)));
typedef bool bool4 __attribute__((ext_vector_type(4)));

int4 blend(bool4 cond, int4 a, int4 b) { return cond ? a : b; }
```

### Vector Literals

Vector literals can be used to create vectors from a set of scalars, or
vectors. Either parentheses or braces form can be used. In the parentheses
form the number of literal values specified must be one, i.e., referring to a
scalar value, or must match the size of the vector type being created. If a
single scalar literal value is specified, the scalar literal value will be
replicated to all the components of the vector type. In the brackets form any
number of literals can be specified. For example:

```c++
typedef int v4si __attribute__((__vector_size__(16)));
typedef float float4 __attribute__((ext_vector_type(4)));
typedef float float2 __attribute__((ext_vector_type(2)));

v4si vsi = (v4si){1, 2, 3, 4};
float4 vf = (float4)(1.0f, 2.0f, 3.0f, 4.0f);
vector int vi1 = (vector int)(1);    // vi1 will be (1, 1, 1, 1).
vector int vi2 = (vector int){1};    // vi2 will be (1, 0, 0, 0).
vector int vi3 = (vector int)(1, 2); // error
vector int vi4 = (vector int){1, 2}; // vi4 will be (1, 2, 0, 0).
vector int vi5 = (vector int)(1, 2, 3, 4);
float4 vf = (float4)((float2)(1.0f, 2.0f), (float2)(3.0f, 4.0f));
```

### Vector Operations

The table below shows the support for each operation by vector extension. A
dash indicates that an operation is not accepted according to a corresponding
specification.

| Operator | OpenCL | AltiVec | GCC | NEON | SVE | RVV |
| --- | --- | --- | --- | --- | --- | --- |
| `[]` | yes | yes | yes | yes | yes | yes |
| unary operators `+`, `-` | yes | yes | yes | yes | yes | yes |
| `++`, `--` | yes | yes | yes | no | no | no |
| `+`,`-`,`*`,`/`,`%` | yes | yes | yes | yes | yes | yes |
| bitwise operators `&`,`\|`,`^`,`~` | yes | yes | yes | yes | yes | yes |
| `>>`,`<<` | yes | yes | yes | yes | yes | yes |
| `!`, `&&`, `\|\|` | yes | -- | yes | yes | yes | yes |
| `==`, `!=`, `>`, `<`, `>=`, `<=` | yes | yes | yes | yes | yes | yes |
| `=` | yes | yes | yes | yes | yes | yes |
| `?:` <a class="footnote-reference brackets" href="#id5" id="id1" role="doc-noteref">[1]</a> | yes | -- | yes | yes | yes | yes |
| `sizeof` | yes | yes | yes | yes | yes <a class="footnote-reference brackets" href="#vls" id="id2" role="doc-noteref">[2]</a> | yes <a class="footnote-reference brackets" href="#vls" id="id3" role="doc-noteref">[2]</a> |
| C-style cast | yes | yes | yes | no | no | yes |
| `reinterpret_cast` | yes | no | yes | no | no | yes |
| `static_cast` | yes | no | yes | no | no | yes |
| `const_cast` | no | no | no | no | no | no |
| address `&v[i]` | no | no | no <a class="footnote-reference brackets" href="#id6" id="id4" role="doc-noteref">[3]</a> | no | no | no |

Both SVE and RVV define sizeless vector types which cannot be used in globals,
structs, unions, or arrays. Both provide an attribute (`arm_sve_vector_bits`
and `riscv_rvv_vector_bits` respectively) to create fixed-length
vector-length-specific (VLS) variants that remove these restrictions. Using
these attributes requires the command line option `-msve-vector-bits=<N>` or
`-mrvv-vector-bits=<N>` respectively. For SVE, the operators above are
supported on both sizeless and VLS types. For RVV, the operators are only
supported on VLS types.

See also `langext-builtin-shufflevector`, `langext-builtin-convertvector`.

<aside class="footnote-list brackets">
<aside class="footnote brackets" id="id5" role="doc-footnote">
<span class="label"><span class="fn-bracket">[</span><a role="doc-backlink" href="#id1">1</a><span class="fn-bracket">]</span></span>
<p>ternary operator(?:) has different behaviors depending on the condition
operand's vector type. If the condition is a GNU vector (i.e.,
<code>__vector_size__</code>), a NEON vector, an SVE vector or an RVV vector,
it's only available in C++ and uses normal bool conversions (that is, != 0).
If it's an extension (OpenCL) vector, it's only available in C and OpenCL C.
And it selects based on the signedness of the condition operands (OpenCL v1.1 s6.3.9).</p>
</aside>
<aside class="footnote brackets" id="vls" role="doc-footnote">
<span class="label"><span class="fn-bracket">[</span>2<span class="fn-bracket">]</span></span>
<span class="backrefs">(<a role="doc-backlink" href="#id2">1</a>,<a role="doc-backlink" href="#id3">2</a>)</span>
<p>sizeof can only be used on vector length specific SVE and RVV types.</p>
</aside>
<aside class="footnote brackets" id="id6" role="doc-footnote">
<span class="label"><span class="fn-bracket">[</span><a role="doc-backlink" href="#id4">3</a><span class="fn-bracket">]</span></span>
<p>Clang does not allow the address of an element to be taken while GCC
allows this. This is intentional for vectors with a boolean element type and
not implemented otherwise.</p>
</aside>
</aside>

### Vector Builtins

**Note: The implementation of vector builtins is work-in-progress and incomplete.**

In addition to the operators mentioned above, Clang provides a set of builtins
to perform additional operations on certain scalar and vector types.

Let `T` be one of the following types:

- an integer type (as in C23 6.2.5p22), but excluding enumerated types and `bool`
- the standard floating types `float` or `double`
- a half-precision floating point type, if one is supported on the target
- a vector type.

For scalar types, consider the operation applied to a vector with a single element.

*Vector Size*
To determine the number of elements in a vector, use `__builtin_vectorelements()`.
For fixed-sized vectors, e.g., defined via `__attribute__((vector_size(N)))` or ARM
NEON's vector types (e.g., `uint16x8_t`), this returns the constant number of
elements at compile-time. For scalable vectors, e.g., SVE or RISC-V V, the number of
elements is not known at compile-time and is determined at runtime. This builtin can
be used, e.g., to increment the loop-counter in vector-type agnostic loops.

*Elementwise Builtins*

Each builtin returns a vector equivalent to applying the specified operation
elementwise to the input.

Unless specified otherwise operation(±0) = ±0 and operation(±infinity) = ±infinity

The following elementwise intrinsics can be used in constant expressions:

- `__builtin_elementwise_abs`
- `__builtin_elementwise_add_sat`
- `__builtin_elementwise_bitreverse`
- `__builtin_elementwise_clmul`
- `__builtin_elementwise_clzg`
- `__builtin_elementwise_ctzg`
- `__builtin_elementwise_fma`
- `__builtin_elementwise_fshl`
- `__builtin_elementwise_fshr`
- `__builtin_elementwise_max`
- `__builtin_elementwise_min`
- `__builtin_elementwise_pdep`
- `__builtin_elementwise_pext`
- `__builtin_elementwise_popcount`
- `__builtin_elementwise_sub_sat`

No implicit promotion of integer types takes place. The mixing of integer types
of different sizes and signs is forbidden in binary and ternary builtins.

| Name                                           | Operation                                                                                                                                                                                                                                                                                                          | Supported element types                      |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------- |
| `T __builtin_elementwise_abs(T x)`             | return the absolute value of a number x; the absolute value of the most negative integer remains the most negative integer                                                                                                                                                                                         | signed integer and floating point types      |
| `T __builtin_elementwise_fma(T x, T y, T z)`   | fused multiply add, (x * y) + z.                                                                                                                                                                                                                                                                                   | floating point types                         |
| `T __builtin_elementwise_ceil(T x)`            | return the smallest integral value greater than or equal to x                                                                                                                                                                                                                                                      | floating point types                         |
| `T __builtin_elementwise_sin(T x)`             | return the sine of x interpreted as an angle in radians                                                                                                                                                                                                                                                            | floating point types                         |
| `T __builtin_elementwise_cos(T x)`             | return the cosine of x interpreted as an angle in radians                                                                                                                                                                                                                                                          | floating point types                         |
| `T __builtin_elementwise_tan(T x)`             | return the tangent of x interpreted as an angle in radians                                                                                                                                                                                                                                                         | floating point types                         |
| `T __builtin_elementwise_asin(T x)`            | return the arcsine of x interpreted as an angle in radians                                                                                                                                                                                                                                                         | floating point types                         |
| `T __builtin_elementwise_acos(T x)`            | return the arccosine of x interpreted as an angle in radians                                                                                                                                                                                                                                                       | floating point types                         |
| `T __builtin_elementwise_atan(T x)`            | return the arctangent of x interpreted as an angle in radians                                                                                                                                                                                                                                                      | floating point types                         |
| `T __builtin_elementwise_atan2(T y, T x)`      | return the arctangent of y/x                                                                                                                                                                                                                                                                                       | floating point types                         |
| `T __builtin_elementwise_sinh(T x)`            | return the hyperbolic sine of angle x in radians                                                                                                                                                                                                                                                                   | floating point types                         |
| `T __builtin_elementwise_cosh(T x)`            | return the hyperbolic cosine of angle x in radians                                                                                                                                                                                                                                                                 | floating point types                         |
| `T __builtin_elementwise_tanh(T x)`            | return the hyperbolic tangent of angle x in radians                                                                                                                                                                                                                                                                | floating point types                         |
| `T __builtin_elementwise_floor(T x)`           | return the largest integral value less than or equal to x                                                                                                                                                                                                                                                          | floating point types                         |
| `T __builtin_elementwise_log(T x)`             | return the natural logarithm of x                                                                                                                                                                                                                                                                                  | floating point types                         |
| `T __builtin_elementwise_log2(T x)`            | return the base 2 logarithm of x                                                                                                                                                                                                                                                                                   | floating point types                         |
| `T __builtin_elementwise_log10(T x)`           | return the base 10 logarithm of x                                                                                                                                                                                                                                                                                  | floating point types                         |
| `T __builtin_elementwise_popcount(T x)`        | return the number of 1 bits in x                                                                                                                                                                                                                                                                                   | integer types                                |
| `T __builtin_elementwise_pow(T x, T y)`        | return x raised to the power of y                                                                                                                                                                                                                                                                                  | floating point types                         |
| `T __builtin_elementwise_bitreverse(T x)`      | return the integer represented after reversing the bits of x                                                                                                                                                                                                                                                       | integer types                                |
| `T __builtin_elementwise_exp(T x)`             | returns the base-e exponential, e^x, of the specified value                                                                                                                                                                                                                                                        | floating point types                         |
| `T __builtin_elementwise_exp2(T x)`            | returns the base-2 exponential, 2^x, of the specified value                                                                                                                                                                                                                                                        | floating point types                         |
| `T __builtin_elementwise_exp10(T x)`           | returns the base-10 exponential, 10^x, of the specified value                                                                                                                                                                                                                                                      | floating point types                         |
| `T __builtin_elementwise_ldexp(T x, IntT y)`   | returns the product of x and 2 raised to the power y. y must be an integer type matching the shape of x.                                                                                                                                                                                                           | T: floating point types, IntT: integer types |
| `T __builtin_elementwise_sqrt(T x)`            | return the square root of a floating-point number                                                                                                                                                                                                                                                                  | floating point types                         |
| `T __builtin_elementwise_roundeven(T x)`       | round x to the nearest integer value in floating point format, rounding halfway cases to even (that is, to the nearest value that is an even integer), regardless of the current rounding direction.                                                                                                               | floating point types                         |
| `T __builtin_elementwise_round(T x)`           | round x to the nearest integer value in floating point format, rounding halfway cases away from zero, regardless of the current rounding direction. May raise floating-point exceptions.                                                                                                                           | floating point types                         |
| `T __builtin_elementwise_trunc(T x)`           | return the integral value nearest to but no larger in magnitude than x                                                                                                                                                                                                                                             | floating point types                         |
| `T __builtin_elementwise_nearbyint(T x)`       | round x to the nearest integer value in floating point format, rounding according to the current rounding direction. May not raise the inexact floating-point exception. This is treated the same as `__builtin_elementwise_rint` unless `FENV_ACCESS is enabled`.               | floating point types                         |
| `T __builtin_elementwise_rint(T x)`            | round x to the nearest integer value in floating point format, rounding according to the current rounding direction. May raise floating-point exceptions. This is treated the same as `__builtin_elementwise_nearbyint` unless `FENV_ACCESS is enabled`.                         | floating point types                         |
| `T __builtin_elementwise_canonicalize(T x)`    | return the platform specific canonical encoding of a floating-point number                                                                                                                                                                                                                                         | floating point types                         |
| `T __builtin_elementwise_copysign(T x, T y)`   | return the magnitude of x with the sign of y.                                                                                                                                                                                                                                                                      | floating point types                         |
| `T __builtin_elementwise_fmod(T x, T y)`       | return the floating-point remainder of (x/y) whose sign matches the sign of x.                                                                                                                                                                                                                                     | floating point types                         |
| `T __builtin_elementwise_max(T x, T y)`        | return x or y, whichever is larger For floating point types, follows semantics of maxNum in IEEE 754-2008. See [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                   | integer floating point types (deprecated)    |
| `T __builtin_elementwise_min(T x, T y)`        | return x or y, whichever is smaller For floating point types, follows semantics of minNum in IEEE 754-2008. See [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                  | integer floating point types (deprecated)    |
| `T __builtin_elementwise_maxnum(T x, T y)`     | return x or y, whichever is larger. Follows IEEE 754-2008 semantics (maxNum) with +0.0>-0.0. See [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                                 | floating point types                         |
| `T __builtin_elementwise_minnum(T x, T y)`     | return x or y, whichever is smaller. Follows IEEE 754-2008 semantics (minNum) with +0.0>-0.0. See [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                                | floating point types                         |
| `T __builtin_elementwise_add_sat(T x, T y)`    | return the sum of x and y, clamped to the range of representable values for the signed/unsigned integer type.                                                                                                                                                                                                      | integer types                                |
| `T __builtin_elementwise_sub_sat(T x, T y)`    | return the difference of x and y, clamped to the range of representable values for the signed/unsigned integer type.                                                                                                                                                                                               | integer types                                |
| `T __builtin_elementwise_maximum(T x, T y)`    | return x or y, whichever is larger. Follows IEEE 754-2019 semantics, see [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                                                         | floating point types                         |
| `T __builtin_elementwise_minimum(T x, T y)`    | return x or y, whichever is smaller. Follows IEEE 754-2019 semantics, see [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                                                        | floating point types                         |
| `T __builtin_elementwise_maximumnum(T x, T y)` | return x or y, whichever is larger. Follows IEEE 754-2019 semantics, see [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                                                         | floating point types                         |
| `T __builtin_elementwise_minimumnum(T x, T y)` | return x or y, whichever is smaller. Follows IEEE 754-2019 semantics, see [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                                                                                                                                                        | floating point types                         |
| `T __builtin_elementwise_fshl(T x, T y, T z)`  | perform a funnel shift left. Concatenate x and y (x is the most significant bits of the wide value), the combined value is shifted left by z (modulo the bit width of the original arguments), and the most significant bits are extracted to produce a result that is the same size as the original arguments.    | integer types                                |
| `T __builtin_elementwise_fshr(T x, T y, T z)`  | perform a funnel shift right. Concatenate x and y (x is the most significant bits of the wide value), the combined value is shifted right by z (modulo the bit width of the original arguments), and the least significant bits are extracted to produce a result that is the same size as the original arguments. | integer types                                |
| `T __builtin_elementwise_clzg(T x[, T y])`     | return the number of leading 0 bits in the first argument. If the first argument is 0 and an optional second argument is provided, the second argument is returned. It is undefined behaviour if the first argument is 0 and no second argument is provided.                                                       | integer types                                |
| `T __builtin_elementwise_ctzg(T x[, T y])`     | return the number of trailing 0 bits in the first argument. If the first argument is 0 and an optional second argument is provided, the second argument is returned. It is undefined behaviour if the first argument is 0 and no second argument is provided.                                                      | integer types                                |
| `T __builtin_elementwise_clmul(T x, T y)`      | perform a carry-less multiplication of x and y, returning the least significant bits of the wide result.                                                                                                                                                                                                           | integer types                                |
| `T __builtin_elementwise_pext(T x, T m)`       | extract bits from x selected by the mask m, pack them contiguously into the least significant bits of the result, and zero the rest.                                                                                                                                                                               | integer types                                |
| `T __builtin_elementwise_pdep(T x, T m)`       | deposit the least significant bits of x at the positions where m has a 1-bit, and zero the rest.                                                                                                                                                                                                                   | integer types                                |

*Reduction Builtins*

Each builtin returns a scalar equivalent to applying the specified
operation(x, y) as recursive even-odd pairwise reduction to all vector
elements. `operation(x, y)` is repeatedly applied to each non-overlapping
even-odd element pair with indices `i * 2` and `i * 2 + 1` with
`i in [0, Number of elements / 2)`. If the number of elements is not a
power of 2, the vector is widened with neutral elements for the reduction
at the end to the next power of 2.

These reductions support both fixed-sized and scalable vector types.

The integer reduction intrinsics, including `__builtin_reduce_max`,
`__builtin_reduce_min`, `__builtin_reduce_add`, `__builtin_reduce_mul`,
`__builtin_reduce_and`, `__builtin_reduce_or`, and `__builtin_reduce_xor`,
can be called in a `constexpr` context.

Example:

```c++
__builtin_reduce_add([e3, e2, e1, e0]) = __builtin_reduced_add([e3 + e2, e1 + e0])
                                       = (e3 + e2) + (e1 + e0)
```

Let `VT` be a vector type and `ET` the element type of `VT`.

| Name                                            | Operation                                                                                                                                                                                | Supported element types          |
| ----------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------- |
| `ET __builtin_reduce_max(VT a)`                 | return the largest element of the vector. The floating point result will always be a number unless all elements of the vector are NaN.                                                   | integer and floating point types |
| `ET __builtin_reduce_min(VT a)`                 | return the smallest element of the vector. The floating point result will always be a number unless all elements of the vector are NaN.                                                  | integer and floating point types |
| `ET __builtin_reduce_add(VT a)`                 | +                                                                                                                                                                                        | integer types                    |
| `ET __builtin_reduce_mul(VT a)`                 | \*                                                                                                                                                                                       | integer types                    |
| `ET __builtin_reduce_and(VT a)`                 | &                                                                                                                                                                                        | integer types                    |
| `ET __builtin_reduce_or(VT a)`                  | \|                                                                                                                                                                                       | integer types                    |
| `ET __builtin_reduce_xor(VT a)`                 | ^                                                                                                                                                                                        | integer types                    |
| `ET __builtin_reduce_maximum(VT a)`             | return the largest element of the vector. Follows IEEE 754-2019 semantics, see [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                         | floating point types             |
| `ET __builtin_reduce_minimum(VT a)`             | return the smallest element of the vector. Follows IEEE 754-2019 semantics, see [LangRef](http://llvm.org/docs/LangRef.html#i-fminmax-family) for the comparison.                        | floating point types             |
| `ET __builtin_reduce_assoc_fadd(VT a[, ET s])`  | associative floating-point add reduction.                                                                                                                                                | floating point types             |
| `ET __builtin_reduce_in_order_fadd(VT a, ET s)` | in order floating-point add reduction, initializing the accumulator with `(ET)s`, then adding each lane of the `a` in-order, starting from lane 0. The additions cannot be reassociated. | floating point types             |

*Masked Builtins*

Each builtin accesses memory according to a provided boolean mask. These are
provided as `__builtin_masked_load` and `__builtin_masked_store`. The first
argument is always a boolean mask vector. The `__builtin_masked_load` builtin
takes an optional third vector argument that will be used for the result of the
masked-off lanes. These builtins assume the memory is unaligned, use
`__builtin_assume_aligned` if alignment is desired.

The `__builtin_masked_expand_load` and `__builtin_masked_compress_store`
builtins have the same interface but store the result in consecutive indices.
Effectively this performs the `if (mask[i]) val[i] = ptr[j++]` and `if
(mask[i]) ptr[j++] = val[i]` pattern respectively.

The `__builtin_masked_gather` and `__builtin_masked_scatter` builtins handle
non-sequential memory access for vector types. These use a base pointer and a
vector of integer indices to gather memory into a vector type or scatter it to
separate indices.

Example:

```c++
using v8b = bool [[clang::ext_vector_type(8)]];
using v8i = int [[clang::ext_vector_type(8)]];

v8i load(v8b mask, int *ptr) { return __builtin_masked_load(mask, ptr); }

v8i load_expand(v8b mask, int *ptr) {
  return __builtin_masked_expand_load(mask, ptr);
}

void store(v8b mask, v8i val, int *ptr) {
  __builtin_masked_store(mask, val, ptr);
}

void store_compress(v8b mask, v8i val, int *ptr) {
  __builtin_masked_compress_store(mask, val, ptr);
}

v8i gather(v8b mask, v8i idx, int *ptr) {
  return __builtin_masked_gather(mask, idx, ptr);
}

void scatter(v8b mask, v8i val, v8i idx, int *ptr) {
  __builtin_masked_scatter(mask, idx, val, ptr);
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
