# Clang Language Extensions: Target-Specific Extensions

Clang supports some language features conditionally on some targets.

### AMDGPU Language Extensions

#### `__builtin_amdgcn_fence`

`__builtin_amdgcn_fence` emits a fence.

- `unsigned` atomic ordering, e.g., `__ATOMIC_ACQUIRE`
- `const char *` synchronization scope, e.g., `workgroup`
- Zero or more `const char *` address spaces names.

The address spaces arguments must be one of the following string literals:

- `"local"`
- `"global"`

If one or more address space name are provided, the code generator will attempt
to emit potentially faster instructions that order access to at least those
address spaces.
Emitting such instructions may not always be possible and the compiler is free
to fence more aggressively.

If no address spaces names are provided, all address spaces are fenced.

```c++
// Fence all address spaces.
__builtin_amdgcn_fence(__ATOMIC_SEQ_CST, "workgroup");
__builtin_amdgcn_fence(__ATOMIC_ACQUIRE, "agent");

// Fence only requested address spaces.
__builtin_amdgcn_fence(__ATOMIC_SEQ_CST, "workgroup", "local")
__builtin_amdgcn_fence(__ATOMIC_SEQ_CST, "workgroup", "local", "global")
```

#### `__builtin_amdgcn_processor_is` and `__builtin_amdgcn_is_invocable`

`__builtin_amdgcn_processor_is` and `__builtin_amdgcn_is_invocable` provide
a functional mechanism for programatically querying:

- the identity of the current target processor;
- the capability of the current target processor to invoke a particular builtin.

**Syntax**:

```c
__amdgpu_feature_predicate_t __builtin_amdgcn_processor_is(const char*);
__amdgpu_feature_predicate_t __builtin_amdgcn_is_invocable(builtin_name);
```

**Example of use**:

```c++
if (__builtin_amdgcn_processor_is("gfx1201") ||
    __builtin_amdgcn_is_invocable(__builtin_amdgcn_s_sleep_var))
  __builtin_amdgcn_s_sleep_var(x);

if (!__builtin_amdgcn_processor_is("gfx906"))
  __builtin_amdgcn_s_wait_event_export_ready();
else if (__builtin_amdgcn_processor_is("gfx1010") ||
         __builtin_amdgcn_processor_is("gfx1101"))
  __builtin_amdgcn_s_ttracedata_imm(1);

while (__builtin_amdgcn_processor_is("gfx1101")) *p += x;

do {
  break;
} while (__builtin_amdgcn_processor_is("gfx1010"));

for (; __builtin_amdgcn_processor_is("gfx1201"); ++*p) break;

if (__builtin_amdgcn_is_invocable(__builtin_amdgcn_s_wait_event_export_ready))
  __builtin_amdgcn_s_wait_event_export_ready();
else if (__builtin_amdgcn_is_invocable(__builtin_amdgcn_s_ttracedata_imm))
  __builtin_amdgcn_s_ttracedata_imm(1);

do {
  break;
} while (
    __builtin_amdgcn_is_invocable(__builtin_amdgcn_global_load_tr_b64_i32));

for (; __builtin_amdgcn_is_invocable(__builtin_amdgcn_permlane64); ++*p)
  break;
```

**Description**:

The builtins return a value of type `__amdgpu_feature_predicate_t`, which is a
target specific type that behaves as if its C++ definition was the following:

```c++
struct __amdgpu_feature_predicate_t {
  __amdgpu_feature_predicate_t() = delete;
  __amdgpu_feature_predicate_t(const __amdgpu_feature_predicate_t&) = delete;
  __amdgpu_feature_predicate_t(__amdgpu_feature_predicate_t&&) = delete;

  explicit
  operator bool() const noexcept;
};
```

The builtins can be used in C as well, wherein the
`__amdgpu_feature_predicate_t` type behaves as an opaque, forward declared
type with conditional automated conversion to `_Bool` when used as the
predicate argument to a control structure:

```c
struct __amdgpu_feature_predicate_t ret();     // Error
void arg(struct __amdgpu_feature_predicate_t); // Error
void local() {
  struct __amdgpu_feature_predicate_t x;       // Error
  struct __amdgpu_feature_predicate_t y =
      __builtin_amdgcn_processor_is("gfx900"); // Error
}
void valid_use() {
  _Bool x = (_Bool)__builtin_amdgcn_processor_is("gfx900"); // OK
  if (__builtin_amdgcn_processor_is("gfx900"))       // Implicit cast to _Bool
    return;
  for (; __builtin_amdgcn_processor_is("gfx900");)   // Implicit cast to _Bool
    break;
  while (__builtin_amdgcn_processor_is("gfx900"))    // Implicit cast to _Bool
    break;
  do {
    break;
  } while (__builtin_amdgcn_processor_is("gfx900")); // Implicit cast to _Bool

  __builtin_amdgcn_processor_is("gfx900") ? x : !x;
}
```

The boolean interpretation of the predicate values returned by the builtins:

- indicates whether the current target matches the argument; the argument MUST
  be a string literal and a valid AMDGPU target
- indicates whether the builtin function passed as the argument can be invoked
  by the current target; the argument MUST be either a generic or AMDGPU
  specific builtin name

When invoked while compiling for a concrete target, the builtins are evaluated
early by Clang, and never produce any CodeGen effects / have no observable
side-effects in IR. Conversely, when compiling for AMDGCN flavoured SPIR-v,
which is an abstract target, a series of specialization constants are implicitly
created, in correspondence with the predicates. These predicates get resolved
when finalizing the compilation process for a concrete target, and shall reflect
the latter's identity and features. Thus, it is possible to author high-level
code, in e.g. HIP, that is target adaptive in a dynamic fashion, contrary to
macro based mechanisms.

#### `__builtin_amdgcn_ballot_w{32,64}`

`__builtin_amdgcn_ballot_w{32,64}` returns a bitmask that contains its
boolean argument as a bit for every lane of the current wave that is currently
active (i.e., that is converged with the executing thread), and a 0 bit for
every lane that is not active.

The result is uniform, i.e., it is the same in every active thread of the wave.

#### `__builtin_amdgcn_inverse_ballot_w{32,64}`

Given a wave-uniform bitmask, `__builtin_amdgcn_inverse_ballot_w{32,64}(mask)`
returns the bit at the position of the current lane. It is almost equivalent to
`(mask & (1 << lane_id)) != 0`, except that its behavior is only defined if
the given mask has the same value for all active lanes of the current wave.

#### `__builtin_amdgcn_av_{load,store}_{b8,b16,b32,b64,b128}`

Signature:

```c
typedef __attribute__((__vector_size__(2 * sizeof(unsigned int)))) unsigned int v2u;
typedef __attribute__((__vector_size__(4 * sizeof(unsigned int)))) unsigned int v4u;

unsigned char __builtin_amdgcn_av_load_b8(unsigned char *src, int scope);
unsigned short __builtin_amdgcn_av_load_b16(unsigned short *src, int scope);
unsigned int __builtin_amdgcn_av_load_b32(unsigned int *src, int scope);
v2u __builtin_amdgcn_av_load_b64(v2u *src, int scope);
v4u __builtin_amdgcn_av_load_b128(v4u *src, int scope);

void __builtin_amdgcn_av_store_b8(unsigned char *dst, unsigned char data, int scope);
void __builtin_amdgcn_av_store_b16(unsigned short *dst, unsigned short data, int scope);
void __builtin_amdgcn_av_store_b32(unsigned int *dst, unsigned int data, int scope);
void __builtin_amdgcn_av_store_b64(v2u *dst, v2u data, int scope);
void __builtin_amdgcn_av_store_b128(v4u *dst, v4u data, int scope);
```

Load or store 8, 16, 32, 64 or 128 bits from or to memory with cache behavior
specified by `scope`, which is one of the `__MEMORY_SCOPE_*` macros defined for
`scoped atomic builtins`.

The pointer argument must point to the global or generic address space.

These builtins are supported on gfx9, gfx10, gfx11, and gfx12 targets.

They map to the LLVM intrinsics `llvm.amdgcn.av.load.b{8,16,32,64,128}` and
`llvm.amdgcn.av.store.b{8,16,32,64,128}` documented in [User Guide for AMDGPU Backend](https://llvm.org/docs/AMDGPUUsage.html).

### ARM/AArch64 Language Extensions

#### Memory Barrier Intrinsics

Clang implements the `__dmb`, `__dsb` and `__isb` intrinsics as defined
in the [Arm C Language Extensions](https://github.com/ARM-software/acle/releases).
Note that these intrinsics are implemented as motion barriers that block
reordering of memory accesses and side effect instructions. Other instructions
like simple arithmetic may be reordered around the intrinsic. If you expect to
have no reordering at all, use inline assembly instead.

#### Pointer Authentication

See `PointerAuthentication`.

### X86/X86-64 Language Extensions

The X86 backend has these language extensions:

#### Memory references to specified segments

Annotating a pointer with address space #256 causes it to be code generated
relative to the X86 GS segment register, address space #257 causes it to be
relative to the X86 FS segment, and address space #258 causes it to be
relative to the X86 SS segment. Note that this is a very very low-level
feature that should only be used if you know what you're doing (for example in
an OS kernel).

Here is an example:

```c++
#define GS_RELATIVE __attribute__((address_space(256)))
int foo(int GS_RELATIVE *P) {
  return *P;
}
```

Which compiles to (on X86-32):

```gas
_foo:
        movl    4(%esp), %eax
        movl    %gs:(%eax), %eax
        ret
```

You can also use the GCC compatibility macros `__seg_fs` and `__seg_gs` for
the same purpose. The preprocessor symbols `__SEG_FS` and `__SEG_GS`
indicate their support.

### PowerPC Language Extensions

#### Set the Floating Point Rounding Mode

PowerPC64/PowerPC64le supports the builtin function `__builtin_setrnd` to set
the floating point rounding mode. This function will use the least significant
two bits of integer argument to set the floating point rounding mode.

```c++
double __builtin_setrnd(int mode);
```

The effective values for mode are:

> - 0 - round to nearest
> - 1 - round to zero
> - 2 - round to +infinity
> - 3 - round to -infinity

Note that the mode argument will modulo 4, so if the integer argument is greater
than 3, it will only use the least significant two bits of the mode.
Namely, `__builtin_setrnd(102))` is equal to `__builtin_setrnd(2)`.

#### PowerPC cache builtins

The PowerPC architecture specifies instructions implementing cache operations.
Clang provides builtins that give direct programmer access to these cache
instructions.

Currently the following builtins are implemented in clang:

`__builtin_dcbf` copies the contents of a modified block from the data cache
to main memory and flushes the copy from the data cache.

**Syntax**:

```c
void __dcbf(const void* addr); /* Data Cache Block Flush */
```

**Example of Use**:

```c
int a = 1;
__builtin_dcbf (&a);
```

### z/OS Language Extensions

#### z/OS builtins

z/OS supports builtins for compare-and-swap operations that generate the
corresponding z/OS assembly instructions (CS, CSG, CDSG). These builtins compare
the value pointed to by oldptr to the value pointed to by curptr. If they are
equal, the value pointed to by newword (or newword itself for `__cs`) is
copied into the location pointed to by curptr. If they are unequal, the value
pointed to by curptr is copied into the location pointed to by oldptr.
The builtins return 0 if the values are equal, or 1 if they are unequal.

- `int __cs(unsigned int *oldptr, unsigned int *curptr, unsigned int newword)`

  Generates a 4-byte compare-and-swap using the CS instruction.
  Use `__cs` instead of `__cs1` when the newword arg is an r-value instead
  of an l-value.

- `int __cs1(void *oldptr, void *curptr, void *newword)`

  Generates a 4-byte compare-and-swap using the CS instruction.

- `int __csg(void *oldptr, void *curptr, void *newword)`

  Generates an 8-byte compare-and-swap using the CSG instruction.

- `int __cds1(void *oldptr, void *curptr, void *newword)`

  Generates an 8-byte compare-and-swap using the CSG instruction.

- `int __cdsg(void *oldptr, void *curptr, void *newword)`

  Generates a 16-byte compare-and-swap using the CDSG instruction.

#### ASM string literal encoding

On z/OS, the system default encoding is IBM-1047, which has implications for
ASM strings. See
[String literal encoding in ASM statements](#string-literal-encoding-in-asm-statements)
for details.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
