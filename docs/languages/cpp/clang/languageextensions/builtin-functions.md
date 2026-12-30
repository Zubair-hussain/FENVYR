# Clang Language Extensions: Builtin Functions

Clang supports a number of builtin library functions with the same syntax as
GCC, including things like `__builtin_nan`, `__builtin_constant_p`,
`__builtin_choose_expr`, `__builtin_types_compatible_p`,
`__builtin_assume_aligned`, `__sync_fetch_and_add`, etc. In addition to
the GCC builtins, Clang supports a number of builtins that GCC does not, which
are listed here.

Please note that Clang does not and will not support all of the GCC builtins
for vector operations. Instead of using builtins, you should use the functions
defined in target-specific header files like `<xmmintrin.h>`, which define
portable wrappers for these. Many of the Clang versions of these functions are
implemented directly in terms of `extended vector support` instead of builtins, in order to reduce the number of
builtins that we need to implement.

### `__builtin_alloca`

`__builtin_alloca` is used to dynamically allocate memory on the stack. Memory
is automatically freed upon function termination.

**Syntax**:

```c++
void *__builtin_alloca(size_t n);
```

**Example of Use**:

```c++
void init(float* data, size_t nbelems);
void process(float* data, size_t nbelems);
int foo(size_t n) {
  auto mem = (float*)__builtin_alloca(n * sizeof(float));
  init(mem, n);
  process(mem, n);
  /* mem is automatically freed at this point */
}
```

**Description**:

`__builtin_alloca` is meant to be used to allocate a dynamic amount of memory
on the stack. This amount is subject to stack allocation limits.

Query for this feature with `__has_builtin(__builtin_alloca)`.

### `__builtin_alloca_with_align`

`__builtin_alloca_with_align` is used to dynamically allocate memory on the
stack while controlling its alignment. Memory is automatically freed upon
function termination.

**Syntax**:

```c++
void *__builtin_alloca_with_align(size_t n, size_t align);
```

**Example of Use**:

```c++
void init(float* data, size_t nbelems);
void process(float* data, size_t nbelems);
int foo(size_t n) {
  auto mem = (float*)__builtin_alloca_with_align(
                      n * sizeof(float),
                      CHAR_BIT * alignof(float));
  init(mem, n);
  process(mem, n);
  /* mem is automatically freed at this point */
}
```

**Description**:

`__builtin_alloca_with_align` is meant to be used to allocate a dynamic amount of memory
on the stack. It is similar to `__builtin_alloca` but accepts a second
argument whose value is the alignment constraint, as a power of 2 in *bits*.

Query for this feature with `__has_builtin(__builtin_alloca_with_align)`.

### `__builtin_assume`

`__builtin_assume` is used to provide the optimizer with a boolean
invariant that is defined to be true.

**Syntax**:

```c++
constexpr void __builtin_assume(bool);
```

**Example of Use**:

```c++
int foo(int x) {
    __builtin_assume(x != 0);
    // The optimizer may short-circuit this check using the invariant.
    if (x == 0)
          return do_something();
    return do_something_else();
}
```

**Description**:

The boolean argument to this function is defined to be true. The optimizer may
analyze the form of the expression provided as the argument and deduce from
that information used to optimize the program. If the condition is violated
during execution, the behavior is undefined. The argument itself is never
evaluated, so any side effects of the expression will be discarded.

Query for this feature with `__has_builtin(__builtin_assume)`.

### `__builtin_assume_separate_storage`

`__builtin_assume_separate_storage` is used to provide the optimizer with the
knowledge that its two arguments point to separately allocated objects.

**Syntax**:

```c++
void __builtin_assume_separate_storage(const volatile void *, const volatile void *);
```

**Example of Use**:

```c++
int foo(int *x, int *y) {
    __builtin_assume_separate_storage(x, y);
    *x = 0;
    *y = 1;
    // The optimizer may optimize this to return 0 without reloading from *x.
    return *x;
}
```

**Description**:

The arguments to this function are assumed to point into separately allocated
storage (either different variable definitions or different dynamic storage
allocations). The optimizer may use this fact to aid in alias analysis. If the
arguments point into the same storage, the behavior is undefined. Note that the
definition of "storage" here refers to the outermost enclosing allocation of any
particular object (so for example, it's never correct to call this function
passing the addresses of fields in the same struct, elements of the same array,
etc.).

Query for this feature with `__has_builtin(__builtin_assume_separate_storage)`.

### `__builtin_assume_dereferenceable`

`__builtin_assume_dereferenceable` is used to provide the optimizer with the
knowledge that the pointer argument P is dereferenceable up to at least the
specified number of bytes.

**Syntax**:

```c++
void __builtin_assume_dereferenceable(const void *, size_t);
```

**Example of Use**:

```c++
int foo(int *x, int y) {
    __builtin_assume_dereferenceable(x, sizeof(int));
    int z = 0;
    if (y == 1) {
      // The optimizer may execute the load of x unconditionally due to
      // __builtin_assume_dereferenceable guaranteeing sizeof(int) bytes can
      // be loaded speculatively without trapping.
      z = *x;
    }
    return z;
}
```

**Description**:

The arguments to this function provide a start pointer `P` and a size `S`.
`S` must be at least 1 and a constant. The optimizer may assume that `S`
bytes are dereferenceable starting at `P`. Note that this does not necessarily
imply that `P` is non-null as `nullptr` can be dereferenced in some cases.
The assumption also does not imply that `P` is not dereferenceable past `S`
bytes.

Query for this feature with `__has_builtin(__builtin_assume_dereferenceable)`.

### `__builtin_offsetof`

`__builtin_offsetof` is used to implement the `offsetof` macro, which
calculates the offset (in bytes) to a given member of the given type.

**Syntax**:

```c++
constexpr size_t __builtin_offsetof(type-name, member-designator);
```

**Example of Use**:

```c++
struct S {
  char c;
  int i;
  struct T {
    float f[2];
  } t;
};

const int offset_to_i = __builtin_offsetof(struct S, i);
const int ext1 = __builtin_offsetof(struct U { int i; }, i); // C extension
const int offset_to_subobject = __builtin_offsetof(struct S, t.f[1]);
```

**Description**:

This builtin is usable in an integer constant expression which returns a value
of type `size_t`. The value returned is the offset in bytes to the subobject
designated by the member-designator from the beginning of an object of type
`type-name`. Clang extends the required standard functionality in the
following way:

- In C language modes, the first argument may be the definition of a new type.
  Any type declared this way is scoped to the nearest scope containing the call
  to the builtin.

Query for this feature with `__has_builtin(__builtin_offsetof)`.

### `__builtin_get_vtable_pointer`

`__builtin_get_vtable_pointer` loads and authenticates the primary vtable
pointer from an instance of a polymorphic C++ class. This builtin is needed
for directly loading the vtable pointer when on platforms using
`PointerAuthentication`.

**Syntax**:

```c++
void* __builtin_get_vtable_pointer(T*);
```

**Example of Use**:

```c++
struct PolymorphicClass {
  virtual ~PolymorphicClass();
};

PolymorphicClass anInstance;
const void* vtablePointer = __builtin_get_vtable_pointer(&anInstance);
```

**Description**:

The `__builtin_get_vtable_pointer` builtin loads the primary vtable
pointer from a polymorphic C++ type. If the target platform authenticates
vtable pointers, this builtin will perform the authentication and produce
the underlying raw pointer. The object being queried must be polymorphic,
and so must also be a complete type.

Query for this feature with `__has_builtin(__builtin_get_vtable_pointer)`.

### `__builtin_call_with_static_chain`

`__builtin_call_with_static_chain` is used to perform a static call while
updating the static chain register.

**Syntax**:

```c++
T __builtin_call_with_static_chain(T expr, void *ptr);
```

**Example of Use**:

```c++
auto v = __builtin_call_with_static_chain(foo(3), foo);
```

**Description**:

This builtin returns `expr` after checking that `expr` is a non-member
static call expression. The call to that expression is made while using `ptr`
as a function pointer stored in a dedicated register to implement *static chain*
calling convention, as used by some language to implement closures or nested
functions.

Query for this feature with `__has_builtin(__builtin_call_with_static_chain)`.

### `__builtin_readcyclecounter`

`__builtin_readcyclecounter` is used to access the cycle counter register (or
a similar low-latency, high-accuracy clock) on those targets that support it.

**Syntax**:

```c++
unsigned long long __builtin_readcyclecounter();
```

**Example of Use**:

```c++
unsigned long long t0 = __builtin_readcyclecounter();
do_something();
unsigned long long t1 = __builtin_readcyclecounter();
unsigned long long cycles_to_do_something = t1 - t0; // assuming no overflow
```

**Description**:

The `__builtin_readcyclecounter()` builtin returns the cycle counter value,
which may be either global or process/thread-specific depending on the target.
As the backing counters often overflow quickly (on the order of seconds) this
should only be used for timing small intervals. When not supported by the
target, the return value is always zero. This builtin takes no arguments and
produces an unsigned long long result.

Query for this feature with `__has_builtin(__builtin_readcyclecounter)`. Note
that even if present, its use may depend on run-time privilege or other OS
controlled state.

### `__builtin_readsteadycounter`

`__builtin_readsteadycounter` is used to access the fixed frequency counter
register (or a similar steady-rate clock) on those targets that support it.
The function is similar to `__builtin_readcyclecounter` above except that the
frequency is fixed, making it suitable for measuring elapsed time.

**Syntax**:

```c++
unsigned long long __builtin_readsteadycounter();
```

**Example of Use**:

```c++
unsigned long long t0 = __builtin_readsteadycounter();
do_something();
unsigned long long t1 = __builtin_readsteadycounter();
unsigned long long secs_to_do_something = (t1 - t0) / tick_rate;
```

**Description**:

The `__builtin_readsteadycounter()` builtin returns the frequency counter value.
When not supported by the target, the return value is always zero. This builtin
takes no arguments and produces an unsigned long long result. The builtin does
not guarantee any particular frequency, only that it is stable. Knowledge of the
counter's true frequency will need to be provided by the user.

Query for this feature with `__has_builtin(__builtin_readsteadycounter)`.

### `__builtin_cpu_supports`

**Syntax**:

```c++
int __builtin_cpu_supports(const char *features);
```

**Example of Use:**:

```c++
if (__builtin_cpu_supports("sve"))
  sve_code();
```

**Description**:

The `__builtin_cpu_supports` function detects if the run-time CPU supports
features specified in string argument. It returns a positive integer if all
features are supported and 0 otherwise. Feature names are target specific. On
AArch64, features are combined using `+` like this
`__builtin_cpu_supports("flagm+sha3+lse+rcpc2+fcma+memtag+bti+sme2")`.
If a feature name is not supported, Clang will issue a warning and replace
builtin by the constant 0.

Query for this feature with `__has_builtin(__builtin_cpu_supports)`.

### `__builtin_dump_struct`

**Syntax**:

```c++
void __builtin_dump_struct(&some_struct, some_printf_func, args...);
```

**Examples**:

```c++
struct S {
  int x, y;
  float f;
  struct T {
    int i;
  } t;
};

void func(struct S *s) {
  __builtin_dump_struct(s, printf);
}
```

Example output:

```none
struct S {
  int x = 100
  int y = 42
  float f = 3.141593
  struct T t = {
    int i = 1997
  }
}
```

```c++
#include <string>
struct T { int a, b; };
constexpr void constexpr_sprintf(std::string &out, const char *format,
                                 auto ...args) {
  // ...
}
constexpr std::string dump_struct(auto &x) {
  std::string s;
  __builtin_dump_struct(&x, constexpr_sprintf, s);
  return s;
}
static_assert(dump_struct(T{1, 2}) == R"(struct T {
  int a = 1
  int b = 2
}
)");
```

**Description**:

The `__builtin_dump_struct` function is used to print the fields of a simple
structure and their values for debugging purposes. The first argument of the
builtin should be a pointer to a complete record type to dump. The second argument `f`
should be some callable expression, and can be a function object or an overload
set. The builtin calls `f`, passing any further arguments `args...`
followed by a `printf`-compatible format string and the corresponding
arguments. `f` may be called more than once, and `f` and `args` will be
evaluated once per call. In C++, `f` may be a template or overload set and
resolve to different functions for each call.

In the format string, a suitable format specifier will be used for builtin
types that Clang knows how to format. This includes standard builtin types, as
well as aggregate structures, `void*` (printed with `%p`), and `const
char*` (printed with `%s`). A `*%p` specifier will be used for a field
that Clang doesn't know how to format, and the corresponding argument will be a
pointer to the field. This allows a C++ templated formatting function to detect
this case and implement custom formatting. A `*` will otherwise not precede a
format specifier.

This builtin does not return a value.

This builtin can be used in constant expressions.

Query for this feature with `__has_builtin(__builtin_dump_struct)`

### `__builtin_shufflevector`

`__builtin_shufflevector` is used to express generic vector
permutation/shuffle/swizzle operations. This builtin is also very important
for the implementation of various target-specific header files like
`<xmmintrin.h>`. This builtin can be used within constant expressions.

**Syntax**:

```c++
constexpr T __builtin_shufflevector(T vec1, T vec2, integer index1, integer index2, ...);
```

**Examples**:

```c++
// identity operation - return 4-element vector v1.
__builtin_shufflevector(v1, v1, 0, 1, 2, 3)

// "Splat" element 0 of V1 into a 4-element result.
__builtin_shufflevector(V1, V1, 0, 0, 0, 0)

// Reverse 4-element vector V1.
__builtin_shufflevector(V1, V1, 3, 2, 1, 0)

// Concatenate every other element of 4-element vectors V1 and V2.
__builtin_shufflevector(V1, V2, 0, 2, 4, 6)

// Concatenate every other element of 8-element vectors V1 and V2.
__builtin_shufflevector(V1, V2, 0, 2, 4, 6, 8, 10, 12, 14)

// Shuffle v1 with some elements being undefined. Not allowed in constexpr.
__builtin_shufflevector(v1, v1, 3, -1, 1, -1)
```

**Description**:

The first two arguments to `__builtin_shufflevector` are vectors that have
the same element type. The remaining arguments are a list of integers that
specify the elements indices of the first two vectors that should be extracted
and returned in a new vector. These element indices are numbered sequentially
starting with the first vector, continuing into the second vector. Thus, if
`vec1` is a 4-element vector, index 5 would refer to the second element of
`vec2`. An index of -1 can be used to indicate that the corresponding element
in the returned vector is a don't care and can be optimized by the backend.
Values of -1 are not supported in constant expressions.

The result of `__builtin_shufflevector` is a vector with the same element
type as `vec1`/`vec2` but that has an element count equal to the number of
indices specified.

Query for this feature with `__has_builtin(__builtin_shufflevector)`.

### `__builtin_convertvector`

`__builtin_convertvector` is used to express generic vector
type-conversion operations. The input vector and the output vector
type must have the same number of elements. This builtin can be used within
constant expressions.

**Syntax**:

```c++
constexpr R __builtin_convertvector(T src_vec, type-id R);
```

**Examples**:

```c++
typedef double vector4double __attribute__((__vector_size__(32)));
typedef float  vector4float  __attribute__((__vector_size__(16)));
typedef short  vector4short  __attribute__((__vector_size__(8)));
vector4float vf; vector4short vs;

// convert from a vector of 4 floats to a vector of 4 doubles.
__builtin_convertvector(vf, vector4double)
// equivalent to:
(vector4double) { (double) vf[0], (double) vf[1], (double) vf[2], (double) vf[3] }

// convert from a vector of 4 shorts to a vector of 4 floats.
__builtin_convertvector(vs, vector4float)
// equivalent to:
(vector4float) { (float) vs[0], (float) vs[1], (float) vs[2], (float) vs[3] }
```

**Description**:

The first argument to `__builtin_convertvector` is a vector, and the second
argument is a vector type with the same number of elements as the first
argument.

The result of `__builtin_convertvector` is a vector with the same element
type as the second argument, with a value defined in terms of the action of a
C-style cast applied to each element of the first argument.

Query for this feature with `__has_builtin(__builtin_convertvector)`.

### `__builtin_bitreverse`

**Syntax**:

```c++
constexpr uint8_t  __builtin_bitreverse8(uint8_t x);
constexpr uint16_t __builtin_bitreverse16(uint16_t x);
constexpr uint32_t __builtin_bitreverse32(uint32_t x);
constexpr uint64_t __builtin_bitreverse64(uint64_t x);
constexpr T        __builtin_bitreverseg(T x);
```

**Examples**:

```c++
uint8_t rev_x = __builtin_bitreverse8(x);
uint16_t rev_x = __builtin_bitreverse16(x);
uint32_t rev_y = __builtin_bitreverse32(y);
uint64_t rev_z = __builtin_bitreverse64(z);
uint64_t rev_z = __builtin_bitreverseg(z);
```

**Description**:

The '`__builtin_bitreverse`' family of builtins is used to reverse
the bitpattern of an integer value; for example, `0b10110110` becomes
`0b01101101`. These builtins can be used within constant expressions.

### `__builtin_rotateleft`

**Syntax**:

```c++
constexpr uint8_t  __builtin_rotateleft8(uint8_t x, uint8_t y);
constexpr uint16_t __builtin_rotateleft16(uint16_t x, uint16_t y);
constexpr uint32_t __builtin_rotateleft32(uint32_t x, uint32_t y);
constexpr uint64_t __builtin_rotateleft64(uint64_t x, uint64_t y);
```

**Examples**:

```c++
uint8_t rot_x = __builtin_rotateleft8(x, y);
uint16_t rot_x = __builtin_rotateleft16(x, y);
uint32_t rot_x = __builtin_rotateleft32(x, y);
uint64_t rot_x = __builtin_rotateleft64(x, y);
```

**Description**:

The '`__builtin_rotateleft`' family of builtins is used to rotate
the bits in the first argument by the amount in the second argument.
For example, `0b10000110` rotated left by 11 becomes `0b00110100`.
The shift value is treated as an unsigned amount modulo the size of
the arguments. Both arguments and the result have the bitwidth specified
by the name of the builtin. These builtins can be used within constant
expressions.

### `__builtin_rotateright`

**Syntax**:

```c++
constexpr uint8_t  __builtin_rotateright8(uint8_t x, uint8_t y);
constexpr uint16_t __builtin_rotateright16(uint16_t x, uint16_t y);
constexpr uint32_t __builtin_rotateright32(uint32_t x, uint32_t y);
constexpr uint64_t __builtin_rotateright64(uint64_t x, uint64_t y);
```

**Examples**:

```c++
uint8_t rot_x = __builtin_rotateright8(x, y);
uint16_t rot_x = __builtin_rotateright16(x, y);
uint32_t rot_x = __builtin_rotateright32(x, y);
uint64_t rot_x = __builtin_rotateright64(x, y);
```

**Description**:

The '`__builtin_rotateright`' family of builtins is used to rotate
the bits in the first argument by the amount in the second argument.
For example, `0b10000110` rotated right by 3 becomes `0b11010000`.
The shift value is treated as an unsigned amount modulo the size of
the arguments. Both arguments and the result have the bitwidth specified
by the name of the builtin. These builtins can be used within constant
expressions.

### `__builtin_stdc_rotate_left` and `__builtin_stdc_rotate_right`

**Syntax**:

```c++
constexpr T __builtin_stdc_rotate_left(T value, integer count);
constexpr T __builtin_stdc_rotate_right(T value, integer count);
```

where `T` is any unsigned integer type and `count` is any integer type.

**Description**:

These builtins rotate the bits in `value` by `count` positions. The
`__builtin_stdc_rotate_left` builtin rotates bits to the left, while
`__builtin_stdc_rotate_right` rotates bits to the right. The first
argument (`value`) must be an unsigned integer type, including `_BitInt` types.
The second argument (`count`) can be any integer type. The rotation count is
normalized modulo the bit-width of the value being rotated, with negative
counts converted to equivalent positive rotations (e.g., rotating left
by `-1` is equivalent to rotating left by `BitWidth-1`). These builtins can
be used within constant expressions.

**Example of use**:

```c
unsigned char rotated_left = __builtin_stdc_rotate_left((unsigned char)0xB1, 3);
unsigned int rotated_right = __builtin_stdc_rotate_right(0x12345678U, 8);

unsigned char neg_rotate = __builtin_stdc_rotate_left((unsigned char)0xB1, -1);

unsigned _BitInt(20) value = 0xABCDE;
unsigned _BitInt(20) rotated = __builtin_stdc_rotate_left(value, 5);
```

### `__builtin_stdc_*` bit utilities

**Syntax**:

```c++
constexpr unsigned int __builtin_stdc_leading_zeros(T value);
constexpr unsigned int __builtin_stdc_leading_ones(T value);
constexpr unsigned int __builtin_stdc_trailing_zeros(T value);
constexpr unsigned int __builtin_stdc_trailing_ones(T value);
constexpr unsigned int __builtin_stdc_first_leading_zero(T value);
constexpr unsigned int __builtin_stdc_first_leading_one(T value);
constexpr unsigned int __builtin_stdc_first_trailing_zero(T value);
constexpr unsigned int __builtin_stdc_first_trailing_one(T value);
constexpr unsigned int __builtin_stdc_count_zeros(T value);
constexpr unsigned int __builtin_stdc_count_ones(T value);
constexpr bool         __builtin_stdc_has_single_bit(T value);
constexpr unsigned int __builtin_stdc_bit_width(T value);
constexpr T            __builtin_stdc_bit_floor(T value);
constexpr T            __builtin_stdc_bit_ceil(T value);
constexpr void         __builtin_stdc_memreverse8(size_t n, unsigned char *ptr);
```

where `T` is any unsigned integer type except `bool` and enumeration types,
including `_BitInt` types.

**Description**:

These builtins implement the C23 and C2y `<stdbit.h>` operations. Following the
C standard, `unsigned int` is used as the `generic_return_type` for count and
position queries (`leading_zeros`, `leading_ones`, `trailing_zeros`,
`trailing_ones`, `first_leading_zero`, `first_leading_one`,
`first_trailing_zero`, `first_trailing_one`, `count_zeros`,
`count_ones`, `bit_width`); `has_single_bit` returns `bool`; and
`bit_floor`/`bit_ceil` return the same type as the operand. Zero and
all-ones cases follow the C definitions. All are usable in constant
expressions.

`bool` and enumeration types are rejected as arguments because C does not
permit them for these functions.

As a Clang extension, `_BitInt` types of arbitrary widths are supported. C
only requires support for bit-precise integers whose width matches a standard
or extended integer type.

**Examples**:

```c
unsigned _BitInt(9) x = 0x11;
unsigned int lz  = __builtin_stdc_leading_zeros(x);
unsigned int tz  = __builtin_stdc_trailing_zeros(x);
unsigned int fto = __builtin_stdc_first_trailing_one(x);
unsigned int cz  = __builtin_stdc_count_zeros(x);
bool has_one    = __builtin_stdc_has_single_bit(x);
unsigned _BitInt(9) ceilv  = __builtin_stdc_bit_ceil((unsigned _BitInt(9))5);
unsigned _BitInt(9) floorv = __builtin_stdc_bit_floor((unsigned _BitInt(9))5);
```

### `__builtin_unreachable`

`__builtin_unreachable` is used to indicate that a specific point in the
program cannot be reached, even if the compiler might otherwise think it can.
This is useful to improve optimization and eliminates certain warnings. For
example, without the `__builtin_unreachable` in the example below, the
compiler assumes that the inline asm can fall through and prints a "function
declared '`noreturn`' should not return" warning.

**Syntax**:

```c++
void __builtin_unreachable();
```

**Example of use**:

```c++
void myabort(void) __attribute__((noreturn));
void myabort(void) {
  asm("int3");
  __builtin_unreachable();
}
```

**Description**:

The `__builtin_unreachable()` builtin has completely undefined behavior.
Since it has undefined behavior, it is a statement that it is never reached and
the optimizer can take advantage of this to produce better code. This builtin
takes no arguments and produces a void result.

Query for this feature with `__has_builtin(__builtin_unreachable)`.

### `__builtin_unpredictable`

`__builtin_unpredictable` is used to indicate that a branch condition is
unpredictable by hardware mechanisms such as branch prediction logic.

**Syntax**:

```c++
long __builtin_unpredictable(long expr);
```

**Example of use**:

```c++
if (__builtin_unpredictable(x > 0)) {
   foo();
}
```

**Description**:

The `__builtin_unpredictable()` builtin is expected to be used with control
flow conditions such as in `if` and `switch` statements.

Query for this feature with `__has_builtin(__builtin_unpredictable)`.

### `__builtin_expect`

`__builtin_expect` is used to indicate that the value of an expression is
anticipated to be the same as a statically known result.

**Syntax**:

```c++
constexpr long __builtin_expect(long expr, long val);
```

**Example of use**:

```c++
if (__builtin_expect(x, 0)) {
   bar();
}
```

**Description**:

The `__builtin_expect()` builtin is typically used with control flow
conditions such as in `if` and `switch` statements to help branch
prediction. It means that its first argument `expr` is expected to take the
value of its second argument `val`. It always returns `expr`.

Query for this feature with `__has_builtin(__builtin_expect)`.

### `__builtin_expect_with_probability`

`__builtin_expect_with_probability` is similar to `__builtin_expect` but it
takes a probability as third argument.

**Syntax**:

```c++
constexpr long __builtin_expect_with_probability(long expr, long val, double p);
```

**Example of use**:

```c++
if (__builtin_expect_with_probability(x, 0, .3)) {
   bar();
}
```

**Description**:

The `__builtin_expect_with_probability()` builtin is typically used with
control flow conditions such as in `if` and `switch` statements to help
branch prediction. It means that its first argument `expr` is expected to take
the value of its second argument `val` with probability `p`. `p` must be
within `[0.0 ; 1.0]` bounds. This builtin always returns the value of `expr`.

Query for this feature with `__has_builtin(__builtin_expect_with_probability)`.

### `__builtin_prefetch`

`__builtin_prefetch` is used to communicate with the cache handler to bring
data into the cache before it gets used.

**Syntax**:

```c++
void __builtin_prefetch(const void *addr, int rw=0, int locality=3);
```

**Example of use**:

```c++
__builtin_prefetch(a + i);
```

**Description**:

The `__builtin_prefetch(addr, rw, locality)` builtin is expected to be used to
avoid cache misses when the developer has a good understanding of which data
are going to be used next. `addr` is the address that needs to be brought into
the cache. `rw` indicates the expected access mode: `0` for *read* and `1`
for *write*. In case of *read write* access, `1` is to be used. `locality`
indicates the expected persistence of data in cache, from `0` which means that
data can be discarded from cache after its next use to `3` which means that
data is going to be reused a lot once in cache. `1` and `2` provide
intermediate behavior between these two extremes.

Query for this feature with `__has_builtin(__builtin_prefetch)`.

### `__sync_swap`

`__sync_swap` is used to atomically swap integers or pointers in memory.

**Syntax**:

```c++
T __sync_swap(T *ptr, T value, ...);
```

**Example of Use**:

```c++
int old_value = __sync_swap(&value, new_value);
```

**Description**:

The `__sync_swap()` builtin extends the existing `__sync_*()` family of
atomic intrinsics to allow code to atomically swap the current value with the
new value. More importantly, it helps developers write more efficient and
correct code by avoiding expensive loops around
`__sync_bool_compare_and_swap()` or relying on the platform specific
implementation details of `__sync_lock_test_and_set()`. The
`__sync_swap()` builtin is a full barrier.

### `__builtin_addressof`

`__builtin_addressof` performs the functionality of the built-in `&`
operator, ignoring any `operator&` overload. This is useful in constant
expressions in C++11, where there is no other way to take the address of an
object that overloads `operator&`. Clang automatically adds
`[[clang::lifetimebound]]` to the parameter of `__builtin_addressof`.

**Example of use**:

```c++
template<typename T> constexpr T *addressof(T &value) {
  return __builtin_addressof(value);
}
```

### `__builtin_function_start`

`__builtin_function_start` returns the address of a function body.

**Syntax**:

```c++
constexpr void *__builtin_function_start(function);
```

**Example of use**:

```c++
void a() {}
void *p = __builtin_function_start(a);

class A {
public:
  void a(int n);
  void a();
};

void A::a(int n) {}
void A::a() {}

void *pa1 = __builtin_function_start((void(A::*)(int)) &A::a);
void *pa2 = __builtin_function_start((void(A::*)()) &A::a);
```

**Description**:

The `__builtin_function_start` builtin accepts an argument that can be
constant-evaluated to a function, and returns the address of the function
body. This builtin is not supported on all targets.

The returned pointer may differ from the normally taken function address
and is not safe to call. For example, with `-fsanitize=cfi`, taking a
function address produces a callable pointer to a CFI jump table, while
`__builtin_function_start` returns an address that fails
`cfi-icall` checks.

### `__builtin_operator_new` and `__builtin_operator_delete`

A call to `__builtin_operator_new(args)` is exactly the same as a call to
`::operator new(args)`, except that it allows certain optimizations
that the C++ standard does not permit for a direct function call to
`::operator new` (in particular, removing `new` / `delete` pairs and
merging allocations), and that the call is required to resolve to a
[replaceable global allocation function](https://en.cppreference.com/w/cpp/memory/new/operator_new).

Likewise, `__builtin_operator_delete` is exactly the same as a call to
`::operator delete(args)`, except that it permits optimizations
and that the call is required to resolve to a
[replaceable global deallocation function](https://en.cppreference.com/w/cpp/memory/new/operator_delete).

These builtins are intended for use in the implementation of `std::allocator`
and other similar allocation libraries, and are only available in C++.

Query for this feature with `__has_builtin(__builtin_operator_new)` or
`__has_builtin(__builtin_operator_delete)`:

> - If the value is at least `201802L`, the builtins behave as described above.
> - If the value is non-zero, the builtins may not support calling arbitrary
>   replaceable global (de)allocation functions, but do support calling at least
>   `::operator new(size_t)` and `::operator delete(void*)`.

### `__builtin_trivially_relocate`

**Syntax**:

```c
T *__builtin_trivially_relocate(T *dest, T *src, size_t count);
```

Trivially relocates `count` objects of relocatable, complete type `T`
from `src` to `dest` and returns `dest`.
This builtin is used to implement `std::trivially_relocate`.

### `__builtin_invoke`

**Syntax**:

```c++
template <class Callee, class... Args>
constexpr decltype(auto) __builtin_invoke(Callee&& callee, Args&&... args);
```

`__builtin_invoke` is equivalent to `std::invoke`.

### `__builtin_preserve_access_index`

`__builtin_preserve_access_index` specifies a code section where
array subscript access and structure/union member access are relocatable
under bpf compile-once run-everywhere framework. Debuginfo (typically
with `-g`) is needed, otherwise, the compiler will exit with an error.
The return type for the intrinsic is the same as the type of the
argument.

**Syntax**:

```c
T __builtin_preserve_access_index(T arg);
```

**Example of Use**:

```c
struct t {
  int i;
  int j;
  union {
    int a;
    int b;
  } c[4];
};
struct t *v = ...;
int *pb =__builtin_preserve_access_index(&v->c[3].b);
__builtin_preserve_access_index(v->j);
```

### `__builtin_debugtrap`

`__builtin_debugtrap` causes the program to stop its execution in such a way that a debugger can catch it.

**Syntax**:

```c++
void __builtin_debugtrap();
```

**Description**

`__builtin_debugtrap` is lowered to the [`llvm.debugtrap`](https://llvm.org/docs/LangRef.html#llvm-debugtrap-intrinsic) builtin. It should have the same effect as setting a breakpoint on the line where the builtin is called.

Query for this feature with `__has_builtin(__builtin_debugtrap)`.

### `__builtin_trap`

`__builtin_trap` causes the program to stop its execution abnormally.

**Syntax**:

```c++
void __builtin_trap();
```

**Description**

`__builtin_trap` is lowered to the [`llvm.trap`](https://llvm.org/docs/LangRef.html#llvm-trap-intrinsic) builtin.

Query for this feature with `__has_builtin(__builtin_trap)`.

### `__builtin_arm_trap`

`__builtin_arm_trap` is an AArch64 extension to `__builtin_trap` which also accepts a compile-time constant value, encoded directly into the trap instruction for later inspection.

**Syntax**:

```c++
void __builtin_arm_trap(const unsigned short payload);
```

**Description**

`__builtin_arm_trap` is lowered to the `llvm.aarch64.break` builtin, and then to `brk #payload`.

### `__builtin_verbose_trap`

`__builtin_verbose_trap` causes the program to stop its execution abnormally
and shows a human-readable description of the reason for the termination when a
debugger is attached or in a symbolicated crash log.

**Syntax**:

```c++
void __builtin_verbose_trap(const char *category, const char *reason);
```

**Description**

`__builtin_verbose_trap` is lowered to the [`llvm.trap`](https://llvm.org/docs/LangRef.html#llvm-trap-intrinsic) builtin.
Additionally, clang emits debugging information that represents an artificial
inline frame whose name encodes the category and reason strings passed to the builtin,
prefixed by a "magic" prefix.

For example, consider the following code:

```c++
void foo(int* p) {
  if (p == nullptr)
    __builtin_verbose_trap("check null", "Argument must not be null!");
}
```

The debugging information would look as if it were produced for the following code:

```c++
__attribute__((always_inline))
inline void "__clang_trap_msg$check null$Argument must not be null!"() {
  __builtin_trap();
}

void foo(int* p) {
  if (p == nullptr)
    "__clang_trap_msg$check null$Argument must not be null!"();
}
```

However, the generated code would not actually contain a call to the artificial
function — it only exists in the debugging information.

Query for this feature with `__has_builtin(__builtin_verbose_trap)`. Note that
users need to enable debug information to enable this feature. A call to this
builtin is equivalent to a call to `__builtin_trap` if debug information isn't
enabled.

The optimizer can merge calls to trap with different messages, which degrades
the debugging experience.

### `__builtin_allow_runtime_check`

`__builtin_allow_runtime_check` returns true if the check at the current
program location should be executed. It is expected to be used to implement
`assert` like checks which can be safely removed by the optimizer.

**Syntax**:

```c++
bool __builtin_allow_runtime_check(const char *kind);
```

**Example of use**:

```c++
if (__builtin_allow_runtime_check("mycheck") && !ExpensiveCheck()) {
   abort();
}
```

**Description**

`__builtin_allow_runtime_check` is lowered to the [llvm.allow.runtime.check](https://llvm.org/docs/LangRef.html#llvm-allow-runtime-check-intrinsic)
intrinsic.

The `__builtin_allow_runtime_check()` can be used within control structures
like `if` to guard expensive runtime checks. The return value is determined
by the following compiler options and may differ per call site:

- `-mllvm -lower-allow-check-percentile-cutoff-hot=N`: Disable checks in hot
  code marked by the profile summary with a hotness cutoff in the range
  `[0, 999999]` (a larger N disables more checks).
- `-mllvm -lower-allow-check-random-rate=P`: Keep a check with probability P,
  a floating point number in the range `[0.0, 1.0]`.
- If both options are specified, a check is disabled if either condition is satisfied.
- If neither is specified, all checks are allowed.

Parameter `kind`, currently unused, is a string literal specifying the check
kind. Future compiler versions may use this to allow for more granular control,
such as applying different hotness cutoffs to different check kinds.

Query for this feature with `__has_builtin(__builtin_allow_runtime_check)`.

### `__builtin_nondeterministic_value`

`__builtin_nondeterministic_value` returns a valid nondeterministic value of the same type as the provided argument.

**Syntax**:

```c++
T __builtin_nondeterministic_value(T x);
```

**Examples**:

```c++
int x = __builtin_nondeterministic_value(x);
float y = __builtin_nondeterministic_value(y);
__m256i a = __builtin_nondeterministic_value(a);
```

**Description**

Each call to `__builtin_nondeterministic_value` returns a valid value of the type given by the argument.

The types currently supported are: integer types, floating-point types, vector types.

Query for this feature with `__has_builtin(__builtin_nondeterministic_value)`.

### `__builtin_sycl_unique_stable_name`

`__builtin_sycl_unique_stable_name()` is a builtin that takes a type and
produces a string literal containing a unique name for the type that is stable
across split compilations, mainly to support SYCL/Data Parallel C++ language.

In cases where the split compilation needs to share a unique token for a type
across the boundary (such as in an offloading situation), this name can be used
for lookup purposes, such as in the SYCL Integration Header.

The value of this builtin is computed entirely at compile time, so it can be
used in constant expressions. This value encodes lambda functions based on a
stable numbering order in which they appear in their local declaration contexts.
Once this builtin is evaluated in a constexpr context, it is erroneous to use
it in an instantiation which changes its value.

In order to produce the unique name, the current implementation of the builtin
uses Itanium mangling even if the host compilation uses a different name
mangling scheme at runtime. The mangler marks all the lambdas required to name
the SYCL kernel and emits a stable local ordering of the respective lambdas.
The resulting pattern is demanglable. When non-lambda types are passed to the
builtin, the mangler emits their usual pattern without any special treatment.

**Syntax**:

```c
// Computes a unique stable name for the given type.
constexpr const char * __builtin_sycl_unique_stable_name(type-id);
```

### `__builtin_popcountg`

`__builtin_popcountg` returns the number of 1 bits in the argument. The
argument can be of any unsigned integer type or fixed boolean vector.

**Syntax**:

```c++
constexpr int __builtin_popcountg(T x);
```

**Examples**:

```c++
unsigned int x = 1;
int x_pop = __builtin_popcountg(x);

unsigned long y = 3;
int y_pop = __builtin_popcountg(y);

unsigned _BitInt(128) z = 7;
int z_pop = __builtin_popcountg(z);
```

**Description**:

`__builtin_popcountg` is meant to be a type-generic alternative to the
`__builtin_popcount{,l,ll}` builtins, with support for other integer types,
such as `unsigned __int128` and C23 `unsigned _BitInt(N)`.

### `__builtin_clzg` and `__builtin_ctzg`

`__builtin_clzg` (respectively `__builtin_ctzg`) returns the number of
leading (respectively trailing) 0 bits in the first argument. The first argument
can be of any unsigned integer type or fixed boolean vector.

For boolean vectors, these builtins interpret the vector like a bit-field where
the ith element of the vector is bit i of the bit-field, counting from the
least significant end. `__builtin_clzg` returns the number of zero elements at
the end of the vector, while `__builtin_ctzg` returns the number of zero
elements at the start of the vector.

If the first argument is 0 and an optional second argument of `int` type is
provided, then the second argument is returned. If the first argument is 0, but
only one argument is provided, then the behavior is undefined.

**Syntax**:

```c++
constexpr int __builtin_clzg(T x);
constexpr int __builtin_clzg(T x, int fallback);
constexpr int __builtin_ctzg(T x);
constexpr int __builtin_ctzg(T x, int fallback);
```

**Examples**:

```c++
unsigned int x = 1;
int x_lz = __builtin_clzg(x);
int x_tz = __builtin_ctzg(x);

unsigned long y = 2;
int y_lz = __builtin_clzg(y);
int y_tz = __builtin_ctzg(y);

unsigned _BitInt(128) z = 4;
int z_lz = __builtin_clzg(z);
int z_tz = __builtin_ctzg(z);
```

**Description**:

`__builtin_clzg` (respectively `__builtin_ctzg`) is meant to be a
type-generic alternative to the `__builtin_clz{,l,ll}` (respectively
`__builtin_ctz{,l,ll}`) builtins, with support for other integer types, such
as `unsigned __int128` and C23 `unsigned _BitInt(N)`.

### `__builtin_counted_by_ref`

`__builtin_counted_by_ref` returns a pointer to the count field from the
`counted_by` attribute.

The argument must be a flexible array member or a pointer with the `counted_by`
attribute. If the argument doesn't have the `counted_by` attribute, the builtin
returns `(void *)0`.

**Syntax**:

```c
T *__builtin_counted_by_ref(void *array);
```

**Examples**:

```c
#define alloc(P, FAM, COUNT) ({                                 \
   size_t __ignored_assignment;                                 \
   typeof(P) __p = NULL;                                        \
   __p = malloc(MAX(sizeof(*__p),                               \
                    sizeof(*__p) + sizeof(*__p->FAM) * COUNT)); \
                                                                \
   *_Generic(                                                   \
     __builtin_counted_by_ref(__p->FAM),                        \
       void *: &__ignored_assignment,                           \
       default: __builtin_counted_by_ref(__p->FAM)) = COUNT;    \
                                                                \
   __p;                                                         \
})
```

**Description**:

The `__builtin_counted_by_ref` builtin allows the programmer to prevent a
common error associated with the `counted_by` attribute. When using the
`counted_by` attribute, the `count` field **must** be set before the
flexible array member or pointer can be accessed. Otherwise, the sanitizers may
view such accesses as false positives. For instance, it's not uncommon for
programmers to initialize the flexible array before setting the `count` field:

```c
struct s {
  int dummy;
  short count;
  long array[] __attribute__((counted_by(count)));
};

struct s *ptr = malloc(sizeof(struct s) + sizeof(long) * COUNT);

for (int i = 0; i < COUNT; ++i)
  ptr->array[i] = i;

ptr->count = COUNT;
```

Enforcing the rule that `ptr->count = COUNT;` must occur after every
allocation of a struct with a `counted_by` member is prone to failure in large
code bases. This builtin mitigates this for allocators (like in Linux) that are
implemented in a way where the counter assignment can happen automatically.

**Note:** The value returned by `__builtin_counted_by_ref` cannot be assigned
to a variable, have its address taken, or passed into or returned from a
function, because doing so violates bounds safety conventions.

### `__builtin_stack_address`

`__builtin_stack_address` returns the address that separates the current
function's (i.e. the one calling the builtin) stack space and the region of the
stack that may be modified by called functions. The semantics match those of
GCC's builtin of the same name.

**Syntax**:

```c++
void *__builtin_stack_address();
```

**Example**:

```c++
void *sp = __builtin_stack_address();
```

**Description**:

The address returned by `__builtin_stack_address` identifies the starting
address of the stack region that may be used by called functions.

On some architectures (e.g. x86), it's sufficient to return the value in the
stack pointer register directly. On others (e.g. SPARCv9), adjustments are
required to the value of the stack pointer register.
`__builtin_stack_address` performs the necessary adjustments and returns the
correct boundary address.

### C++ standard library support

Several builtin functions are provided which are intended for implementing C++
standard library functions that require compiler support. These have the same
effect as the corresponding C++ standard library function, but are usually
available in older C++ versions or even in C mode.

| Signature                                                 | Standard function            | C mode | C++ mode |
| --------------------------------------------------------- | ---------------------------- | ------ | -------- |
| `constexpr T *__builtin_launder(T *);`                    | `std::launder`               | all    | all      |
| `constexpr To __builtin_bit_cast(type-id To, From from);` | `std::bit_cast`              | none   | all      |
| `constexpr bool __builtin_is_constant_evaluated();`       | `std::is_constant_evaluated` | none   | all      |
| `consteval bool __builtin_is_within_lifetime(T *);`       | `std::is_within_lifetime`    | none   | C++20    |

### Multiprecision Arithmetic Builtins

Clang provides a set of builtins which expose multiprecision arithmetic in a
manner amenable to C. They all have the following form:

```c
unsigned x = ..., y = ..., carryin = ..., carryout;
unsigned sum = __builtin_addc(x, y, carryin, &carryout);
```

Thus one can form a multiprecision addition chain in the following manner:

```c
unsigned *x, *y, *z, carryin=0, carryout;
z[0] = __builtin_addc(x[0], y[0], carryin, &carryout);
carryin = carryout;
z[1] = __builtin_addc(x[1], y[1], carryin, &carryout);
carryin = carryout;
z[2] = __builtin_addc(x[2], y[2], carryin, &carryout);
carryin = carryout;
z[3] = __builtin_addc(x[3], y[3], carryin, &carryout);
```

The complete list of builtins are:

```c++
constexpr unsigned char      __builtin_addcb (unsigned char x, unsigned char y, unsigned char carryin, unsigned char *carryout);
constexpr unsigned short     __builtin_addcs (unsigned short x, unsigned short y, unsigned short carryin, unsigned short *carryout);
constexpr unsigned           __builtin_addc  (unsigned x, unsigned y, unsigned carryin, unsigned *carryout);
constexpr unsigned long      __builtin_addcl (unsigned long x, unsigned long y, unsigned long carryin, unsigned long *carryout);
constexpr unsigned long long __builtin_addcll(unsigned long long x, unsigned long long y, unsigned long long carryin, unsigned long long *carryout);
constexpr unsigned char      __builtin_subcb (unsigned char x, unsigned char y, unsigned char carryin, unsigned char *carryout);
constexpr unsigned short     __builtin_subcs (unsigned short x, unsigned short y, unsigned short carryin, unsigned short *carryout);
constexpr unsigned           __builtin_subc  (unsigned x, unsigned y, unsigned carryin, unsigned *carryout);
constexpr unsigned long      __builtin_subcl (unsigned long x, unsigned long y, unsigned long carryin, unsigned long *carryout);
constexpr unsigned long long __builtin_subcll(unsigned long long x, unsigned long long y, unsigned long long carryin, unsigned long long *carryout);
```

### Checked Arithmetic Builtins

Clang provides a set of builtins that implement checked arithmetic for security
critical applications in a manner that is fast and easily expressible in C. As
an example of their usage:

```c
errorcode_t security_critical_application(...) {
  unsigned x, y, result;
  ...
  if (__builtin_mul_overflow(x, y, &result))
    return kErrorCodeHackers;
  ...
  use_multiply(result);
  ...
}
```

Clang provides the following checked arithmetic builtins:

```c++
constexpr bool __builtin_add_overflow   (T x, U y, R *sum);
constexpr bool __builtin_sub_overflow   (T x, U y, R *diff);
constexpr bool __builtin_mul_overflow   (T x, U y, R *prod);
constexpr bool __builtin_uadd_overflow  (unsigned x, unsigned y, unsigned *sum);
constexpr bool __builtin_uaddl_overflow (unsigned long x, unsigned long y, unsigned long *sum);
constexpr bool __builtin_uaddll_overflow(unsigned long long x, unsigned long long y, unsigned long long *sum);
constexpr bool __builtin_usub_overflow  (unsigned x, unsigned y, unsigned *diff);
constexpr bool __builtin_usubl_overflow (unsigned long x, unsigned long y, unsigned long *diff);
constexpr bool __builtin_usubll_overflow(unsigned long long x, unsigned long long y, unsigned long long *diff);
constexpr bool __builtin_umul_overflow  (unsigned x, unsigned y, unsigned *prod);
constexpr bool __builtin_umull_overflow (unsigned long x, unsigned long y, unsigned long *prod);
constexpr bool __builtin_umulll_overflow(unsigned long long x, unsigned long long y, unsigned long long *prod);
constexpr bool __builtin_sadd_overflow  (int x, int y, int *sum);
constexpr bool __builtin_saddl_overflow (long x, long y, long *sum);
constexpr bool __builtin_saddll_overflow(long long x, long long y, long long *sum);
constexpr bool __builtin_ssub_overflow  (int x, int y, int *diff);
constexpr bool __builtin_ssubl_overflow (long x, long y, long *diff);
constexpr bool __builtin_ssubll_overflow(long long x, long long y, long long *diff);
constexpr bool __builtin_smul_overflow  (int x, int y, int *prod);
constexpr bool __builtin_smull_overflow (long x, long y, long *prod);
constexpr bool __builtin_smulll_overflow(long long x, long long y, long long *prod);
```

Each builtin performs the specified mathematical operation on the
first two arguments and stores the result in the third argument. If
possible, the result will be equal to mathematically-correct result
and the builtin will return 0. Otherwise, the builtin will return
1 and the result will be equal to the unique value that is equivalent
to the mathematically-correct result modulo two raised to the *k*
power, where *k* is the number of bits in the result type. The
behavior of these builtins is well-defined for all argument values.

The first three builtins work generically for operands of any integer type,
including boolean types. The operands need not have the same type as each
other, or as the result. The other builtins may implicitly promote or
convert their operands before performing the operation.

Query for this feature with `__has_builtin(__builtin_add_overflow)`, etc.

### Floating point builtins

### `__builtin_isfpclass`

`__builtin_isfpclass` is used to test if the specified floating-point values
fall into one of the specified floating-point classes.

**Syntax**:

```c++
constexpr int __builtin_isfpclass(fp_type expr, int mask);
int_vector    __builtin_isfpclass(fp_vector expr, int mask);
```

**Example of use**:

```c++
if (__builtin_isfpclass(x, 448)) {
   // `x` is positive finite value
       ...
}
```

**Description**:

The `__builtin_isfpclass()` builtin is a generalization of functions `isnan`,
`isinf`, `isfinite` and some others defined by the C standard. It tests if
the floating-point value, specified by the first argument, falls into any of data
classes, specified by the second argument. The latter is an integer constant
bitmask expression, in which each data class is represented by a bit
using the encoding:

| Mask value | Data class         | Macro                    |
| ---------- | ------------------ | ------------------------ |
| `0x0001`   | Signaling NaN      | `__FPCLASS_SNAN`         |
| `0x0002`   | Quiet NaN          | `__FPCLASS_QNAN`         |
| `0x0004`   | Negative infinity  | `__FPCLASS_NEGINF`       |
| `0x0008`   | Negative normal    | `__FPCLASS_NEGNORMAL`    |
| `0x0010`   | Negative subnormal | `__FPCLASS_NEGSUBNORMAL` |
| `0x0020`   | Negative zero      | `__FPCLASS_NEGZERO`      |
| `0x0040`   | Positive zero      | `__FPCLASS_POSZERO`      |
| `0x0080`   | Positive subnormal | `__FPCLASS_POSSUBNORMAL` |
| `0x0100`   | Positive normal    | `__FPCLASS_POSNORMAL`    |
| `0x0200`   | Positive infinity  | `__FPCLASS_POSINF`       |

For convenience preprocessor defines macros for these values. The function
returns 1 if `expr` falls into one of the specified data classes, 0 otherwise.

In the example above the mask value `448` (`0x1C0`) contains the bits selecting
positive zero, positive subnormal and positive normal classes.
`__builtin_isfpclass(x, 448)` would return true only if `x` if of any of
these data classes. Using suitable mask value, the function can implement any of
the standard classification functions, for example, `__builtin_isfpclass(x, 3)`
is identical to `isnan`, `__builtin_isfpclass(x, 504)` - to `isfinite`
and so on.

If the first argument is a vector, the function is equivalent to the set of
scalar calls of `__builtin_isfpclass` applied to the input elementwise.

The result of `__builtin_isfpclass` is a boolean value, if the first argument
is a scalar, or an integer vector with the same element count as the first
argument. The element type in this vector has the same bit length as the
element of the first argument type.

This function never raises floating-point exceptions and does not canonicalize
its input. The floating-point argument is not promoted, its data class is
determined based on its representation in its actual semantic type.

### `__builtin_canonicalize`

```c
double __builtin_canonicalize(double);
float __builtin_canonicalizef(float);
long double __builtin_canonicalizel(long double);
```

Returns the platform specific canonical encoding of a floating point
number. This canonicalization is useful for implementing certain
numeric primitives such as frexp. See [LLVM canonicalize intrinsic](https://llvm.org/docs/LangRef.html#llvm-canonicalize-intrinsic) for
more information on the semantics.

### `__builtin_flt_rounds` and `__builtin_set_flt_rounds`

```c
int __builtin_flt_rounds();
void __builtin_set_flt_rounds(int);
```

Returns and sets current floating point rounding mode. The encoding of returned
values and input parameters is same as the result of `FLT_ROUNDS`, specified by C
standard:

- `0` - toward zero
- `1` - to nearest, ties to even
- `2` - toward positive infinity
- `3` - toward negative infinity
- `4` - to nearest, ties away from zero

The effect of passing some other value to `__builtin_flt_rounds` is
implementation-defined. `__builtin_set_flt_rounds` is currently only supported
to work on x86, x86_64, powerpc, powerpc64, Arm and AArch64 targets. These builtins
read and modify the floating-point environment, which is not always allowed and may
have unexpected behavior. Please see the section on [Accessing the floating point environment](UsersManual.md#accessing-the-floating-point-environment) for more information.

### String builtins

```c++
constexpr void    *__builtin_memchr(const void *, int, size_t);
constexpr int      __builtin_memcmp(const void *, const void *, size_t);
constexpr int      __builtin_bcmp(const void *, const void *, size_t); // deprecated BSD / POSIX alias
constexpr char    *__builtin_strchr(const char *, int);
constexpr int      __builtin_strcmp(const char *, const char *);
constexpr size_t   __builtin_strlen(const char *);
constexpr int      __builtin_strncmp(const char *, const char *, size_t);

constexpr wchar_t *__builtin_wmemchr(const wchar_t *, wchar_t, size_t);
constexpr int      __builtin_wmemcmp(const wchar_t *, const wchar_t *, size_t);
constexpr wchar_t *__builtin_wcschr(const wchar_t *, wchar_t);
constexpr int      __builtin_wcscmp(const wchar_t *, const wchar_t *);
constexpr size_t   __builtin_wcslen(const wchar_t *);
constexpr int      __builtin_wcsncmp(const wchar_t *, const wchar_t *, size_t);
constexpr wchar_t *__builtin_wmemchr(const wchar_t *, wchar_t, size_t);
```

Clang provides constant expression evaluation support for builtins forms of
the following functions from the C standard library headers
`<string.h>` and `<wchar.h>`.

In addition to the above, one further builtin is provided:

```c++
constexpr char *__builtin_char_memchr(const char *haystack, int needle, size_t size);
```

`__builtin_char_memchr(a, b, c)` is identical to
`(char*)__builtin_memchr(a, b, c)` except that its use is permitted within
constant expressions in C++11 onwards (where a cast from `void*` to `char*`
is disallowed in general).

Constant evaluation support for the `__builtin_mem*` functions is provided
only for arrays of `char`, `signed char`, `unsigned char`, or `char8_t`,
despite these functions accepting an argument of type `const void*`.

Support for constant expression evaluation for the above builtins can be detected
with `__has_feature(cxx_constexpr_string_builtins)`.

### Variadic function builtins

Clang provides several builtins for working with variadic functions from the C
standard library `<stdarg.h>` header:

- `__builtin_va_list`

A predefined typedef for the target-specific `va_list` type. It is undefined
behavior to use a byte-wise copy of this type produced by calling `memcpy`,
`memmove`, or similar. Valid explicit copies are only produced by calling
`va_copy` or `__builtin_va_copy`.

- `void __builtin_va_start(__builtin_va_list list, <parameter-name>)`

A builtin function for the target-specific `va_start` function-like macro.
The `parameter-name` argument is the name of the parameter preceding the
ellipsis (`...`) in the function signature. Alternatively, in C23 mode or
later, it may be the integer literal `0` if there is no parameter preceding
the ellipsis. This function initializes the given `__builtin_va_list` object.
It is undefined behavior to call this function on an already initialized
`__builtin_va_list` object.

- `void __builtin_c23_va_start(__builtin_va_list list, ...)`

A builtin function for the target-specific `va_start` function-like macro,
available only in C23 and later. The builtin accepts zero or one argument for
the ellipsis (`...`). If such an argument is provided, it should be the name
of the parameter preceding the ellipsis, which is used for compatibility with
C versions before C23. It is an error to provide two or more variadic arguments.
This function initializes the given `__builtin_va_list` object. It is
undefined behavior to call this function on an already initialized
`__builtin_va_list` object.

- `void __builtin_va_end(__builtin_va_list list)`

A builtin function for the target-specific `va_end` function-like macro. This
function finalizes the given `__builtin_va_list` object such that it is no
longer usable unless re-initialized with a call to `__builtin_va_start` or
`__builtin_va_copy`. It is undefined behavior to call this function with a
`list` that has not been initialized by either `__builtin_va_start` or
`__builtin_va_copy`.

- `<type-name> __builtin_va_arg(__builtin_va_list list, <type-name>)`

A builtin function for the target-specific `va_arg` function-like macro. This
function returns the value of the next variadic argument to the call. It is
undefined behavior to call this builtin when there is no next variadic argument
to retrieve or if the next variadic argument does not have a type compatible
with the given `type-name`. The return type of the function is the
`type-name` given as the second argument. It is undefined behavior to call
this function with a `list` that has not been initialized by either
`__builtin_va_start` or `__builtin_va_copy`.

- `void __builtin_va_copy(__builtin_va_list dest, __builtin_va_list src)`

A builtin function for the target-specific `va_copy` function-like macro.
This function initializes `dest` as a copy of `src`. It is undefined
behavior to call this function with an already initialized `dest` argument.

### Memory builtins

Clang provides constant expression evaluation support for builtin forms of the
following functions from the C standard library headers
`<string.h>` and `<wchar.h>`:

```c++
constexpr void    *__builtin_memcpy(void *, const void *, size_t);
constexpr void    *__builtin_memmove(void *, const void *, size_t);
constexpr wchar_t *__builtin_wmemcpy(wchar_t *, const wchar_t *, size_t);
constexpr wchar_t *__builtin_wmemmove(wchar_t *, const wchar_t *, size_t);
```

Constant evaluation support is only provided when the source and destination
are pointers to arrays with the same trivially copyable element type, and the
given size is an exact multiple of the element size that is no greater than
the number of elements accessible through the source and destination operands.

#### Guaranteed inlined copy

```c
void __builtin_memcpy_inline(void *dst, const void *src, size_t size);
```

`__builtin_memcpy_inline` has been designed as a building block for efficient
`memcpy` implementations. It is identical to `__builtin_memcpy` but also
guarantees not to call any external functions. See LLVM IR [llvm.memcpy.inline](https://llvm.org/docs/LangRef.html#llvm-memcpy-inline-intrinsic) intrinsic
for more information.

This is useful to implement a custom version of `memcpy`, implement a
`libc` `memcpy` or work around the absence of a `libc`.

Note that the `size` argument must be a compile time constant.

Note that this intrinsic cannot yet be called in a `constexpr` context.

#### Guaranteed inlined memset

```c
void __builtin_memset_inline(void *dst, int value, size_t size);
```

`__builtin_memset_inline` has been designed as a building block for efficient
`memset` implementations. It is identical to `__builtin_memset` but also
guarantees not to call any external functions. See LLVM IR [llvm.memset.inline](https://llvm.org/docs/LangRef.html#llvm-memset-inline-intrinsic) intrinsic
for more information.

This is useful to implement a custom version of `memset`, implement a
`libc` memset or work around the absence of a `libc`.

Note that the `size` argument must be a compile time constant.

Note that this intrinsic cannot yet be called in a `constexpr` context.

### `__is_bitwise_cloneable`

A type trait is used to check whether a type can be safely copied by `memcpy`.

**Syntax**:

```c++
consteval bool __is_bitwise_cloneable(type-id);
```

**Description**:

Objects of bitwise cloneable types can be bitwise copied by `memcpy`/`memmove`.
The Clang compiler warrants that this behavior is well defined, and won't be
broken by compiler optimizations and sanitizers.

For implicit-lifetime types, the lifetime of the new object is implicitly
started after the copy. For other types (e.g., classes with virtual methods),
the lifetime isn't started, and using the object results in undefined behavior
according to the C++ Standard.

This builtin can be used in constant expressions.

### Atomic Min/Max builtins with memory ordering

There are two atomic builtins with min/max in-memory comparison and swap.
The syntax and semantics are similar to GCC-compatible `__atomic_*` builtins.

- `__atomic_fetch_min`
- `__atomic_fetch_max`

The builtins work with signed and unsigned integers and require to specify memory ordering.
The return value is the original value that was stored in memory before comparison.

Clang provides two additional atomic builtins with incrementing behavior. These
builtins perform an unsigned increment or decrement modulo a wrap-around value.

- `__atomic_fetch_uinc`
- `__atomic_fetch_udec`

See the LLVM IR [atomicrmw](https://llvm.org/docs/LangRef.html#atomicrmw-instruction)
instruction for the complete semantics of uinc_wrap and udec_wrap.

Atomic memory scopes are designed to assist optimizations for systems with
several levels of memory hierarchy like GPUs. The following memory scopes are
currently supported:

Example:

```c
unsigned int val = __atomic_fetch_min(unsigned int *pi, unsigned int ui, __ATOMIC_RELAXED);
```

The third argument is one of the memory ordering specifiers `__ATOMIC_RELAXED`,
`__ATOMIC_CONSUME`, `__ATOMIC_ACQUIRE`, `__ATOMIC_RELEASE`,
`__ATOMIC_ACQ_REL`, or `__ATOMIC_SEQ_CST` following C++11 memory model semantics.

In terms of acquire-release ordering barriers these two operations are always
considered as operations with *load-store* semantics, even when the original value
is not actually modified after comparison.

### `__c11_atomic builtins`

Clang provides a set of builtins which are intended to be used to implement
C11's `<stdatomic.h>` header. These builtins provide the semantics of the
`_explicit` form of the corresponding C11 operation, and are named with a
`__c11_` prefix. The supported operations, and the differences from
the corresponding C11 operations, are:

- `__c11_atomic_init`
- `__c11_atomic_thread_fence`
- `__c11_atomic_signal_fence`
- `__c11_atomic_is_lock_free` (The argument is the size of the
  `_Atomic(...)` object, instead of its address)
- `__c11_atomic_store`
- `__c11_atomic_load`
- `__c11_atomic_exchange`
- `__c11_atomic_compare_exchange_strong`
- `__c11_atomic_compare_exchange_weak`
- `__c11_atomic_fetch_add`
- `__c11_atomic_fetch_sub`
- `__c11_atomic_fetch_and`
- `__c11_atomic_fetch_or`
- `__c11_atomic_fetch_xor`
- `__c11_atomic_fetch_nand` (Nand is not presented in `<stdatomic.h>`)
- `__c11_atomic_fetch_max`
- `__c11_atomic_fetch_min`

The macros `__ATOMIC_RELAXED`, `__ATOMIC_CONSUME`, `__ATOMIC_ACQUIRE`,
`__ATOMIC_RELEASE`, `__ATOMIC_ACQ_REL`, and `__ATOMIC_SEQ_CST` are
provided, with values corresponding to the enumerators of C11's
`memory_order` enumeration.

(Note that Clang additionally provides GCC-compatible `__atomic_*`
builtins and OpenCL 2.0 `__opencl_atomic_*` builtins. The OpenCL 2.0
atomic builtins are an explicit form of the corresponding OpenCL 2.0
builtin function, and are named with a `__opencl_` prefix. The macros
`__OPENCL_MEMORY_SCOPE_WORK_ITEM`, `__OPENCL_MEMORY_SCOPE_WORK_GROUP`,
`__OPENCL_MEMORY_SCOPE_DEVICE`, `__OPENCL_MEMORY_SCOPE_ALL_SVM_DEVICES`,
and `__OPENCL_MEMORY_SCOPE_SUB_GROUP` are provided, with values
corresponding to the enumerators of OpenCL's `memory_scope` enumeration.)

### `__scoped_atomic` builtins

Clang provides a set of atomics taking a memory scope argument. These atomics
are identical to the standard GNU / GCC atomic builtins but taking an extra
memory scope argument. These are designed to be a generic alternative to the
`__opencl_atomic_*` builtin functions for targets that support atomic memory
scopes.

- `__MEMORY_SCOPE_SYSTEM`
- `__MEMORY_SCOPE_DEVICE`
- `__MEMORY_SCOPE_WRKGRP`
- `__MEMORY_SCOPE_CLUSTR`
- `__MEMORY_SCOPE_WVFRNT`
- `__MEMORY_SCOPE_SINGLE`

This controls whether or not the atomic operation is ordered with respect to the
whole system, the current device, an OpenCL workgroup, wavefront, or just a
single thread. If these are used on a target that does not support atomic
scopes, then they will behave exactly as the standard GNU atomic builtins.

### Low-level ARM exclusive memory builtins

Clang provides overloaded builtins giving direct access to the three key ARM
instructions for implementing atomic operations.

```c
T __builtin_arm_ldrex(const volatile T *addr);
T __builtin_arm_ldaex(const volatile T *addr);
int __builtin_arm_strex(T val, volatile T *addr);
int __builtin_arm_stlex(T val, volatile T *addr);
void __builtin_arm_clrex(void);
```

The types `T` currently supported are:

- Integer types with width at most 64 bits (or 128 bits on AArch64).
- Floating-point types
- Pointer types.

Note that the compiler does not guarantee it will not insert stores which clear
the exclusive monitor in between an `ldrex` type operation and its paired
`strex`. In practice this is only usually a risk when the extra store is on
the same cache line as the variable being modified and Clang will only insert
stack stores on its own, so it is best not to use these operations on variables
with automatic storage duration.

Also, loads and stores may be implicit in code written between the `ldrex` and
`strex`. Clang will not necessarily mitigate the effects of these either, so
care should be exercised.

For these reasons the higher level atomic primitives should be preferred where
possible.

### Non-temporal load/store builtins

Clang provides overloaded builtins allowing generation of non-temporal memory
accesses.

```c
T __builtin_nontemporal_load(T *addr);
void __builtin_nontemporal_store(T value, T *addr);
```

The types `T` currently supported are:

- Integer types.
- Floating-point types.
- Vector types.

Note that the compiler does not guarantee that non-temporal loads or stores
will be used.

### C++ Coroutines support builtins

**Warning:** This is a work in progress. Compatibility across Clang/LLVM releases is not
guaranteed.

Clang provides experimental builtins to support C++ Coroutines as defined by
<https://wg21.link/P0057>. The following four are intended to be used by the
standard library to implement the `std::coroutine_handle` type.

**Syntax**:

```c
void  __builtin_coro_resume(void *addr);
void  __builtin_coro_destroy(void *addr);
bool  __builtin_coro_done(void *addr);
void *__builtin_coro_promise(void *addr, int alignment, bool from_promise);
```

**Example of use**:

```c++
template <> struct coroutine_handle<void> {
  void resume() const { __builtin_coro_resume(ptr); }
  void destroy() const { __builtin_coro_destroy(ptr); }
  bool done() const { return __builtin_coro_done(ptr); }
  // ...
protected:
  void *ptr;
};

template <typename Promise> struct coroutine_handle : coroutine_handle<> {
  // ...
  Promise &promise() const {
    return *reinterpret_cast<Promise *>(
      __builtin_coro_promise(ptr, alignof(Promise), /*from-promise=*/false));
  }
  static coroutine_handle from_promise(Promise &promise) {
    coroutine_handle p;
    p.ptr = __builtin_coro_promise(&promise, alignof(Promise),
                                                    /*from-promise=*/true);
    return p;
  }
};
```

Other coroutine builtins are either for internal clang use or for use during
development of the coroutine feature. See [Coroutines in LLVM](https://llvm.org/docs/Coroutines.html#intrinsics) for
more information on their semantics. Note that builtins matching the intrinsics
that take token as the first parameter (llvm.coro.begin, llvm.coro.alloc,
llvm.coro.free and llvm.coro.suspend) omit the token parameter and fill it to
an appropriate value during the emission.

**Syntax**:

```c
size_t __builtin_coro_size();
void  *__builtin_coro_frame();
void  *__builtin_coro_free(void *coro_frame);

void  *__builtin_coro_id(int align, void *promise, void *fnaddr, void *parts);
bool   __builtin_coro_alloc();
void  *__builtin_coro_begin(void *memory);
void   __builtin_coro_end(void *coro_frame, bool unwind);
char   __builtin_coro_suspend(bool final);
```

Note that there is no builtin matching the `llvm.coro.save` intrinsic. LLVM
automatically will insert one if the first argument to `llvm.coro.suspend` is
token `none`. If a user calls `__builtin_suspend`, clang will insert `token none`
as the first argument to the intrinsic.

### Source location builtins

Clang provides builtins to support C++ standard library implementation
of `std::source_location` as specified in C++20. With the exception
of `__builtin_COLUMN`, `__builtin_FILE_NAME` and `__builtin_FUNCSIG`,
these builtins are also implemented by GCC.

**Syntax**:

```c++
consteval const char *__builtin_FILE();
consteval const char *__builtin_FILE_NAME(); // Clang only
consteval const char *__builtin_FUNCTION();
consteval const char *__builtin_FUNCSIG(); // Microsoft
consteval unsigned    __builtin_LINE();
consteval unsigned    __builtin_COLUMN(); // Clang only
consteval const std::source_location::__impl *__builtin_source_location();
```

**Example of use**:

```c++
void my_assert(bool pred, int line = __builtin_LINE(), // Captures line of caller
               const char* file = __builtin_FILE(),
               const char* function = __builtin_FUNCTION()) {
  if (pred) return;
  printf("%s:%d assertion failed in function %s\n", file, line, function);
  std::abort();
}

struct MyAggregateType {
  int x;
  int line = __builtin_LINE(); // captures line where aggregate initialization occurs
};
static_assert(MyAggregateType{42}.line == __LINE__);

struct MyClassType {
  int line = __builtin_LINE(); // captures line of the constructor used during initialization
  constexpr MyClassType(int) { assert(line == __LINE__); }
};
```

**Description**:

The builtins `__builtin_LINE`, `__builtin_FUNCTION`, `__builtin_FUNCSIG`,
`__builtin_FILE` and `__builtin_FILE_NAME` return the values, at the
"invocation point", for `__LINE__`, `__FUNCTION__`, `__FUNCSIG__`,
`__FILE__` and `__FILE_NAME__` respectively. `__builtin_COLUMN` similarly
returns the column, though there is no corresponding macro. These builtins are
constant expressions.

When the builtins appear as part of a default function argument the invocation
point is the location of the caller. When the builtins appear as part of a
default member initializer, the invocation point is the location of the
constructor or aggregate initialization used to create the object. Otherwise
the invocation point is the same as the location of the builtin.

When the invocation point of `__builtin_FUNCTION` is not a function scope, the
empty string is returned.

The builtin `__builtin_COLUMN` returns the offset from the start of the line,
beginning from column 1. [This may differ from other implementations.](https://eel.is/c++draft/support.srcloc#tab:support.srcloc.current-row-3-column-2-sentence-2)

The builtin `__builtin_source_location` returns a pointer to constant static
data of type `std::source_location::__impl`. This type must have already been
defined, and must contain exactly four fields: `const char *_M_file_name`,
`const char *_M_function_name`, `<any-integral-type> _M_line`, and
`<any-integral-type> _M_column`. The fields will be populated in the same
manner as the above four builtins, except that `_M_function_name` is populated
with `__PRETTY_FUNCTION__` rather than `__FUNCTION__`.

### Alignment builtins

Clang provides builtins to support checking and adjusting alignment of
pointers and integers.
These builtins can be used to avoid relying on implementation-defined behavior
of arithmetic on integers derived from pointers.
Additionally, these builtins retain type information and, unlike bitwise
arithmetic, they can perform semantic checking on the alignment value.

**Syntax**:

```c++
constexpr T __builtin_align_up(T value, size_t alignment);
constexpr T __builtin_align_down(T value, size_t alignment);
constexpr bool __builtin_is_aligned(T value, size_t alignment);
```

**Example of use**:

```c++
char* global_alloc_buffer;
void* my_aligned_allocator(size_t alloc_size, size_t alignment) {
  char* result = __builtin_align_up(global_alloc_buffer, alignment);
  // result now contains the value of global_alloc_buffer rounded up to the
  // next multiple of alignment.
  global_alloc_buffer = result + alloc_size;
  return result;
}

void* get_start_of_page(void* ptr) {
  return __builtin_align_down(ptr, PAGE_SIZE);
}

void example(char* buffer) {
   if (__builtin_is_aligned(buffer, 64)) {
     do_fast_aligned_copy(buffer);
   } else {
     do_unaligned_copy(buffer);
   }
}

// In addition to pointers, the builtins can also be used on integer types
// and are evaluatable inside constant expressions.
static_assert(__builtin_align_up(123, 64) == 128, "");
static_assert(__builtin_align_down(123u, 64) == 64u, "");
static_assert(!__builtin_is_aligned(123, 64), "");
```

**Description**:

The builtins `__builtin_align_up`, `__builtin_align_down`, return their
first argument aligned up/down to the next multiple of the second argument.
If the value is already sufficiently aligned, it is returned unchanged.
The builtin `__builtin_is_aligned` returns whether the first argument is
aligned to a multiple of the second argument.
All of these builtins expect the alignment to be expressed as a number of bytes.

These builtins can be used for all integer types as well as (non-function)
pointer types. For pointer types, these builtins operate in terms of the integer
address of the pointer and return a new pointer of the same type (including
qualifiers such as `const`) with an adjusted address.
When aligning pointers up or down, the resulting value must be within the same
underlying allocation or one past the end (see C17 6.5.6p8, C++ [expr.add]).
This means that arbitrary integer values stored in pointer-type variables must
not be passed to these builtins. For those use cases, the builtins can still be
used, but the operation must be performed on the pointer cast to `uintptr_t`.

Null pointers are considered to be aligned to any requested alignment.
Therefore, `__builtin_is_aligned` evaluates to true for null pointer
arguments, and `__builtin_align_up` and `__builtin_align_down` preserve
the null pointer value.

If Clang can determine that the alignment is not a power of two at compile time,
it will result in a compilation failure. If the alignment argument is not a
power of two at run time, the behavior of these builtins is undefined.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
