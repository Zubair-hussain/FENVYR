# Clang Compiler User's Manual: OpenCL Features

Clang can be used to compile OpenCL kernels for execution on a device
(e.g. GPU). It is possible to compile the kernel into a binary (e.g. for AMDGPU)
that can be uploaded to run directly on a device (e.g. using
[clCreateProgramWithBinary](https://www.khronos.org/registry/OpenCL/specs/opencl-1.1.pdf#111)) or
into generic bitcode files loadable into other toolchains.

Compiling to a binary using the default target from the installation can be done
as follows:

```console
$ echo "kernel void k(){}" > test.cl
$ clang test.cl
```

Compiling for a specific target can be done by specifying the triple corresponding
to the target, for example:

```console
$ clang --target=nvptx64-unknown-unknown test.cl
$ clang --target=amdgcn-amd-amdhsa -mcpu=gfx900 test.cl
```

Compiling to bitcode can be done as follows:

```console
$ clang -c -emit-llvm test.cl
```

This will produce a file `test.bc` that can be used in vendor toolchains
to perform machine code generation.

Note that if compiled to bitcode for generic targets such as SPIR/SPIR-V,
portable IR is produced that can be used with various vendor
tools as well as open source tools such as [SPIRV-LLVM Translator](https://github.com/KhronosGroup/SPIRV-LLVM-Translator)
to produce SPIR-V binary. More details are provided in [the offline
compilation from OpenCL kernel sources into SPIR-V using open source
tools](https://github.com/KhronosGroup/OpenCL-Guide/blob/main/chapters/os_tooling.md).
From clang 14 onwards SPIR-V can be generated directly as detailed in
`the SPIR-V support section`.

Clang currently supports OpenCL C language standards up to v2.0. Clang mainly
supports full profile. There is only very limited support of the embedded
profile.
From clang 9 a C++ mode is available for OpenCL (see
`C++ for OpenCL`).

OpenCL v3.0 support is complete but it remains in experimental state, see more
details about the experimental features and limitations in `OpenCLSupport`
page.

### OpenCL Specific Options

Most of the OpenCL build options from [the specification v2.0 section 5.8.4](https://www.khronos.org/registry/cl/specs/opencl-2.0.pdf#200) are available.

Examples:

```console
$ clang -cl-std=CL2.0 -cl-single-precision-constant test.cl
```

Many flags used for the compilation for C sources can also be passed while
compiling for OpenCL, examples: `-c`, `-O<1-4|s>`, `-o`, `-emit-llvm`, etc.

Some extra options are available to support special OpenCL features.

**`-cl-no-stdinc`**

Allows to disable all extra types and functions that are not native to the compiler.
This might reduce the compilation speed marginally but many declarations from the
OpenCL standard will not be accessible. For example, the following will fail to
compile.

```console
$ echo "bool is_wg_uniform(int i){return get_enqueued_local_size(i)==get_local_size(i);}" > test.cl
$ clang -cl-std=CL2.0 -cl-no-stdinc test.cl
error: use of undeclared identifier 'get_enqueued_local_size'
error: use of undeclared identifier 'get_local_size'
```

More information about the standard types and functions is provided in `the
section on the OpenCL Header`.

**`-cl-ext`**

Enables/Disables support of OpenCL extensions and optional features. All OpenCL
targets set a list of extensions that they support. Clang allows to amend this using
the `-cl-ext` flag with a comma-separated list of extensions prefixed with
`'+'` or `'-'`. The syntax: `-cl-ext=<(['-'|'+']<extension>[,])+>`,  where
extensions can be either one of [the OpenCL published extensions](https://www.khronos.org/registry/OpenCL)
or any vendor extension. Alternatively, `'all'` can be used to enable
or disable all known extensions.

Example disabling double support for the 64-bit SPIR-V target:

```console
$ clang -c --target=spirv64 -cl-ext=-cl_khr_fp64 test.cl
```

Note that some generic targets e.g. SPIR/SPIR-V enable all extensions/features in
clang by default.

### OpenCL Targets

OpenCL targets are derived from the regular Clang target classes. The OpenCL
specific parts of the target representation provide address space mapping as
well as a set of supported extensions.

#### Specific Targets

There is a set of concrete HW architectures that OpenCL can be compiled for.

- For AMD target:

  ```console
  $ clang --target=amdgcn-amd-amdhsa -mcpu=gfx900 test.cl
  ```

- For Nvidia architectures:

  ```console
  $ clang --target=nvptx64-unknown-unknown test.cl
  ```

#### Generic Targets

- A SPIR-V binary can be produced for 32- or 64-bit targets.

  ```console
  $ clang --target=spirv32 -c test.cl
  $ clang --target=spirv64 -c test.cl
  ```

  More details can be found in `the SPIR-V support section`.

- SPIR is available as a generic target to allow portable bitcode to be produced
  that can be used across GPU toolchains. The implementation follows [the SPIR
  specification](https://www.khronos.org/spir). There are two flavors
  available for 32 and 64 bits.

  ```console
  $ clang --target=spir test.cl -emit-llvm -c
  $ clang --target=spir64 test.cl -emit-llvm -c
  ```

  Clang will generate SPIR v1.2 compatible IR for OpenCL versions up to 2.0 and
  SPIR v2.0 for OpenCL v2.0 or C++ for OpenCL.

- x86 is used by some implementations that are x86 compatible and currently
  remains for backwards compatibility (with older implementations prior to
  SPIR target support). For "non-SPMD" targets which cannot spawn multiple
  work-items on the fly using hardware, which covers practically all non-GPU
  devices such as CPUs and DSPs, additional processing is needed for the kernels
  to support multiple work-item execution. For this, a 3rd party toolchain,
  such as for example [POCL](http://portablecl.org/), can be used.

  This target does not support multiple memory segments and, therefore, the fake
  address space map can be added using the `-ffake-address-space-map` flag.

  All known OpenCL extensions and features are set to supported in the generic targets,
  however `-cl-ext` flag can be used to toggle individual extensions and
  features.

### OpenCL Header

By default Clang will include standard headers and therefore most of OpenCL
builtin functions and types are available during compilation. The
default declarations of non-native compiler types and functions can be disabled
by using flag `-cl-no-stdinc`.

The following example demonstrates that OpenCL kernel sources with various
standard builtin functions can be compiled without the need for an explicit
includes or compiler flags.

```console
$ echo "bool is_wg_uniform(int i){return get_enqueued_local_size(i)==get_local_size(i);}" > test.cl
$ clang -cl-std=CL2.0 test.cl
```

More information about the default headers is provided in `OpenCLSupport`.

### OpenCL Extensions

Most of the `cl_khr_*` extensions to OpenCL C from [the official OpenCL
registry](https://www.khronos.org/registry/OpenCL/) are available and
configured per target depending on the support available in the specific
architecture.

It is possible to alter the default extensions setting per target using
`-cl-ext` flag. (See `flags description` for more details).

Vendor extensions can be added flexibly by declaring the list of types and
functions associated with each extensions enclosed within the following
compiler pragma directives:

```c
#pragma OPENCL EXTENSION the_new_extension_name : begin
// declare types and functions associated with the extension here
#pragma OPENCL EXTENSION the_new_extension_name : end
```

For example, parsing the following code adds `my_t` type and `my_func`
function to the custom `my_ext` extension.

```c
#pragma OPENCL EXTENSION my_ext : begin
typedef struct{
  int a;
}my_t;
void my_func(my_t);
#pragma OPENCL EXTENSION my_ext : end
```

There is no conflict resolution for identifier clashes among extensions.
It is therefore recommended that the identifiers are prefixed with a
double underscore to avoid clashing with user space identifiers. Vendor
extension should use reserved identifier prefix e.g. amd, arm, intel.

Clang also supports language extensions documented in [The OpenCL C Language
Extensions Documentation](https://github.com/KhronosGroup/Khronosdotorg/blob/main/api/opencl/assets/OpenCL_LangExt.pdf).

### OpenCL-Specific Attributes

OpenCL support in Clang contains a set of attribute taken directly from the
specification as well as additional attributes.

See also `AttributeReference`.

#### nosvm

Clang supports this attribute to comply to OpenCL v2.0 conformance, but it
does not have any effect on the IR. For more details refer to the specification
[section 6.7.2](https://www.khronos.org/registry/cl/specs/opencl-2.0-openclc.pdf#49)

#### opencl_unroll_hint

The implementation of this feature mirrors the unroll hint for C.
More details on the syntax can be found in the specification
[section 6.11.5](https://www.khronos.org/registry/cl/specs/opencl-2.0-openclc.pdf#61)

#### convergent

To make sure no invalid optimizations occur for single program multiple data
(SPMD) / single instruction multiple thread (SIMT) Clang provides attributes that
can be used for special functions that have cross work item semantics.
An example is the subgroup operations such as [intel_sub_group_shuffle](https://www.khronos.org/registry/cl/extensions/intel/cl_intel_subgroups.txt)

```c
// Define custom my_sub_group_shuffle(data, c)
// that makes use of intel_sub_group_shuffle
r1 = ...
if (r0) r1 = computeA();
// Shuffle data from r1 into r3
// of threads id r2.
r3 = my_sub_group_shuffle(r1, r2);
if (r0) r3 = computeB();
```

with non-SPMD semantics this is optimized to the following equivalent code:

```c
r1 = ...
if (!r0)
  // Incorrect functionality! The data in r1
  // have not been computed by all threads yet.
  r3 = my_sub_group_shuffle(r1, r2);
else {
  r1 = computeA();
  r3 = my_sub_group_shuffle(r1, r2);
  r3 = computeB();
}
```

Declaring the function `my_sub_group_shuffle` with the convergent attribute
would prevent this:

```c
my_sub_group_shuffle() __attribute__((convergent));
```

Using `convergent` guarantees correct execution by keeping CFG equivalence
wrt operations marked as `convergent`. CFG `G´` is equivalent to `G` wrt
node `Ni` : `iff ∀ Nj (i≠j)` domination and post-domination relations with
respect to `Ni` remain the same in both `G` and `G´`.

#### noduplicate

`noduplicate` is more restrictive with respect to optimizations than
`convergent` because a convergent function only preserves CFG equivalence.
This allows some optimizations to happen as long as the control flow remains
unmodified.

```c
for (int i=0; i<4; i++)
  my_sub_group_shuffle()
```

can be modified to:

```c
my_sub_group_shuffle();
my_sub_group_shuffle();
my_sub_group_shuffle();
my_sub_group_shuffle();
```

while using `noduplicate` would disallow this. Also `noduplicate` doesn't
have the same safe semantics of CFG as `convergent` and can cause changes in
CFG that modify semantics of the original program.

`noduplicate` is kept for backwards compatibility only and it considered to be
deprecated for future uses.

### C++ for OpenCL

Starting from clang 9 kernel code can contain C++17 features: classes, templates,
function overloading, type deduction, etc. Please note that this is not an
implementation of [OpenCL C++](https://www.khronos.org/registry/OpenCL/specs/2.2/pdf/OpenCL_Cxx.pdf) and
there is no plan to support it in clang in any new releases in the near future.

Clang currently supports C++ for OpenCL 1.0 and 2021.
For detailed information about this language refer to the C++ for OpenCL
Programming Language Documentation available
in [the latest build](https://www.khronos.org/opencl/assets/CXX_for_OpenCL.html)
or in [the official release](https://github.com/KhronosGroup/OpenCL-Docs/releases/tag/cxxforopencl-docrev2021.12).

To enable the C++ for OpenCL mode, pass one of following command line options when
compiling `.clcpp` file:

- C++ for OpenCL 1.0: `-cl-std=clc++`, `-cl-std=CLC++`, `-cl-std=clc++1.0`,
  `-cl-std=CLC++1.0`, `-std=clc++`, `-std=CLC++`, `-std=clc++1.0` or
  `-std=CLC++1.0`.
- C++ for OpenCL 2021: `-cl-std=clc++2021`, `-cl-std=CLC++2021`,
  `-std=clc++2021`, `-std=CLC++2021`.

Example of use:
: ```c++
  template<class T> T add( T x, T y )
  {
    return x + y;
  }

  __kernel void test( __global float* a, __global float* b)
  {
    auto index = get_global_id(0);
    a[index] = add(b[index], b[index+1]);
  }
  ```

  ```console
  clang -cl-std=clc++1.0 test.clcpp
  clang -cl-std=clc++ -c --target=spirv64 test.cl
  ```

By default, files with `.clcpp` extension are compiled with the C++ for
OpenCL 1.0 mode.

```console
clang test.clcpp
```

For backward compatibility files with `.cl` extensions can also be compiled
in C++ for OpenCL mode but the desirable language mode must be activated with
a flag.

```console
clang -cl-std=clc++ test.cl
```

Support of C++ for OpenCL 2021 is currently in experimental phase, refer to
`OpenCLSupport` for more details.

C++ for OpenCL kernel sources can also be compiled online in drivers supporting
[cl_ext_cxx_for_opencl](https://www.khronos.org/registry/OpenCL/extensions/ext/cl_ext_cxx_for_opencl.html)
extension.

#### Constructing and destroying global objects

Global objects with non-trivial constructors require the constructors to be run
before the first kernel using the global objects is executed. Similarly global
objects with non-trivial destructors require destructor invocation just after
the last kernel using the program objects is executed.
In OpenCL versions earlier than v2.2 there is no support for invoking global
constructors. However, an easy workaround is to manually enqueue the
constructor initialization kernel that has the following name scheme
`_GLOBAL__sub_I_<compiled file name>`.
This kernel is only present if there are global objects with non-trivial
constructors present in the compiled binary. One way to check this is by
passing `CL_PROGRAM_KERNEL_NAMES` to `clGetProgramInfo` (OpenCL v2.0
s5.8.7) and then checking whether any kernel name matches the naming scheme of
global constructor initialization kernel above.

Note that if multiple files are compiled and linked into libraries, multiple
kernels that initialize global objects for multiple modules would have to be
invoked.

Applications are currently required to run initialization of global objects
manually before running any kernels in which the objects are used.

```console
clang -cl-std=clc++ test.cl
```

If there are any global objects to be initialized, the final binary will
contain the `_GLOBAL__sub_I_test.cl` kernel to be enqueued.

Note that the manual workaround only applies to objects declared at the
program scope. There is no manual workaround for the construction of static
objects with non-trivial constructors inside functions.

Global destructors can not be invoked manually in the OpenCL v2.0 drivers.
However, all memory used for program scope objects should be released on
`clReleaseProgram`.

#### Libraries

Limited experimental support of C++ standard libraries for OpenCL is
described in `OpenCLSupport` page.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
