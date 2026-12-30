# OpenCL Support: Internals Manual

This section acts as internal documentation for OpenCL features design
as well as some important implementation aspects. It is primarily targeted
at the advanced users and the toolchain developers integrating frontend
functionality as a component.

### OpenCL Metadata

Clang uses metadata to provide additional OpenCL semantics in IR needed for
backends and OpenCL runtime.

Each kernel will have function metadata attached to it, specifying the arguments.
Kernel argument metadata is used to provide source level information for querying
at runtime, for example using the [clGetKernelArgInfo](https://www.khronos.org/registry/OpenCL/specs/opencl-1.2.pdf#167)
call.

Note that `-cl-kernel-arg-info` enables more information about the original
kernel code to be added e.g. kernel parameter names will appear in the OpenCL
metadata along with other information.

The IDs used to encode the OpenCL's logical address spaces in the argument info
metadata follows the SPIR address space mapping as defined in the SPIR
specification [section 2.2](https://www.khronos.org/registry/spir/specs/spir_spec-2.0.pdf#18)

### OpenCL Specific Options

In addition to the options described in `UsersManual` there are the
following options specific to the OpenCL frontend.

All the options in this section are frontend-only and therefore if used
with regular clang driver they require frontend forwarding, e.g. `-cc1`
or `-Xclang`.

Adds most of builtin types and function declarations during compilations. By
default the OpenCL headers are not loaded by the frontend and therefore certain
builtin types and most of builtin functions are not declared. To load them
automatically this flag can be passed to the frontend (see also `the
section on the OpenCL Header`):

> ```console
> $ clang -Xclang -finclude-default-header test.cl
> ```

Alternatively the internal header `opencl-c.h` containing the declarations
can be included manually using `-include` or `-I` followed by the path
to the header location. The header can be found in the clang source tree or
installation directory.

> ```console
> $ clang -I<path to clang sources>/lib/Headers/opencl-c.h test.cl
> $ clang -I<path to clang installation>/lib/clang/<llvm version>/include/opencl-c.h/opencl-c.h test.cl
> ```

In this example it is assumed that the kernel code contains
`#include <opencl-c.h>` just as a regular C include.

Because the header is very large and long to parse, PCH (`PCHInternals`)
and modules (`Modules`) can be used internally to improve the compilation
speed.

To enable modules for OpenCL:

> ```console
> $ clang --target=spir-unknown-unknown -c -emit-llvm -Xclang -finclude-default-header -fmodules -fimplicit-module-maps -fmodules-cache-path=<path to the generated module> test.cl
> ```

Another way to circumvent long parsing latency for the OpenCL builtin
declarations is to use mechanism enabled by `-fdeclare-opencl-builtins` flag that is available as an alternative
feature.

In addition to regular header includes with builtin types and functions using
`-finclude-default-header`, clang
supports a fast mechanism to declare builtin functions with
`-fdeclare-opencl-builtins`. This does not declare the builtin types and
therefore it has to be used in combination with `-finclude-default-header`
if full functionality is required.

**Example of Use**:

> ```console
> $ clang -Xclang -fdeclare-opencl-builtins test.cl
> ```

Overrides the target address space map with a fake map.
This allows adding explicit address space IDs to the bitcode for non-segmented
memory architectures that do not have separate IDs for each of the OpenCL
logical address spaces by default. Passing `-ffake-address-space-map` will
add/override address spaces of the target compiled for with the following values:
`1-global`, `2-constant`, `3-local`, `4-generic`. The private address
space is represented by the absence of an address space attribute in the IR (see
also `the section on the address space attribute`).

> ```console
> $ clang -cc1 -ffake-address-space-map test.cl
> ```

### OpenCL builtins

**Clang builtins**

There are some standard OpenCL functions that are implemented as Clang builtins:

- All pipe functions from [section 6.13.16.2/6.13.16.3](https://www.khronos.org/registry/cl/specs/opencl-2.0-openclc.pdf#160) of
  the OpenCL v2.0 kernel language specification.
- Address space qualifier conversion functions `to_global`/`to_local`/`to_private`
  from [section 6.13.9](https://www.khronos.org/registry/cl/specs/opencl-2.0-openclc.pdf#101).
- All the `enqueue_kernel` functions from [section 6.13.17.1](https://www.khronos.org/registry/cl/specs/opencl-2.0-openclc.pdf#164) and
  enqueue query functions from [section 6.13.17.5](https://www.khronos.org/registry/cl/specs/opencl-2.0-openclc.pdf#171).

**Fast builtin function declarations**

The implementation of the fast builtin function declarations (available via the
`-fdeclare-opencl-builtins option`) consists
of the following main components:

- A TableGen definitions file `OpenCLBuiltins.td`. This contains a compact
  representation of the supported builtin functions. When adding new builtin
  function declarations, this is normally the only file that needs modifying.
- A Clang TableGen emitter defined in `ClangOpenCLBuiltinEmitter.cpp`. During
  Clang build time, the emitter reads the TableGen definition file and
  generates `OpenCLBuiltins.inc`. This generated file contains various tables
  and functions that capture the builtin function data from the TableGen
  definitions in a compact manner.
- OpenCL specific code in `SemaLookup.cpp`. When `Sema::LookupBuiltin`
  encounters a potential builtin function, it will check if the name corresponds
  to a valid OpenCL builtin function. If so, all overloads of the function are
  inserted using `InsertOCLBuiltinDeclarationsFromTable` and overload
  resolution takes place.

### OpenCL Extensions and Features

Clang implements various extensions to OpenCL kernel languages.

New functionality is accepted as soon as the documentation is detailed to the
level sufficient to be implemented. There should be an evidence that the
extension is designed with implementation feasibility in consideration and
assessment of complexity for C/C++ based compilers. Alternatively, the
documentation can be accepted in a format of a draft that can be further
refined during the implementation.

#### Implementation guidelines

This section explains how to extend clang with the new functionality.

**Parsing functionality**

If a new extension is added it needs to be added to the clang frontend source
code. This also means that the associated macro indicating the presence of the
extension should be added to clang.

The default flow for adding a new extension into the frontend is to
modify [OpenCLExtensions.def](https://github.com/llvm/llvm-project/blob/main/clang/include/clang/Basic/OpenCLExtensions.def),
containing the list of all extensions and optional features supported by
the frontend.

This will add the macro automatically and also add a field in the target
options `clang::TargetOptions::OpenCLFeaturesMap` to control the exposure
of the new extension during the compilation.

Note that by default targets like `SPIR-V`, `SPIR` or `X86` expose all the OpenCL
extensions. For all other targets the configuration has to be made explicitly.

Note that the target extension support performed by clang can be overridden
with `-cl-ext` command-line flags.

**Library functionality**

If an extension adds functionality that does not modify standard language
parsing it may not require modifying anything other than header files and
`OpenCLBuiltins.td` detailed in `OpenCL builtins`.
Most commonly such extensions add functionality via libraries (by adding
non-native types or functions) parsed regularly. Similar to other languages this
is the most common way to add new functionality.

Clang has standard headers where new types and functions are being added,
for more details refer to
`the section on the OpenCL Header`.
**Pragmas**

Some extensions alter standard parsing dynamically via pragmas.

Clang provides a mechanism to add the standard extension pragma
`OPENCL EXTENSION` by setting a dedicated flag in the extension list entry of
`OpenCLExtensions.def`. Note that there is no default behavior for the
standard extension pragmas as it is not specified (for the standards up to and
including version 3.0) in a sufficient level of detail and, therefore,
there is no default functionality provided by clang.

Pragmas without detailed information of their behavior (e.g. an explanation of
changes it triggers in the parsing) should not be added to clang. Moreover, the
pragmas should provide useful functionality to the user. For example, such
functionality should address a practical use case and not be redundant i.e.
cannot be achieved using existing features.

Note that some legacy extensions (published prior to OpenCL 3.0) still
provide some non-conformant functionality for pragmas e.g. add diagnostics on
the use of types or functions. This functionality is not guaranteed to remain in
future releases. However, any future changes should not affect backward
compatibility.

### Address spaces attribute

Clang has arbitrary address space support using the `address_space(N)`
attribute, where `N` is an integer number in the range specified in the
Clang source code. This addresses spaces can be used along with the OpenCL
address spaces however when such addresses spaces converted to/from OpenCL
address spaces the behavior is not governed by OpenCL specification.

An OpenCL implementation provides a list of standard address spaces using
keywords: `private`, `local`, `global`, and `generic`. In the AST and
in the IR each of the address spaces will be represented by unique number
provided in the Clang source code. The specific IDs for an address space do not
have to match between the AST and the IR. Typically in the AST address space
numbers represent logical segments while in the IR they represent physical
segments.
Therefore, machines with flat memory segments can map all AST address space
numbers to the same physical segment ID or skip address space attribute
completely while generating the IR. However, if the address space information
is needed by the IR passes e.g. to improve alias analysis, it is recommended
to keep it and only lower to reflect physical memory segments in the late
machine passes. The mapping between logical and target address spaces is
specified in the Clang's source code.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenCLSupport.html. Licence: Apache-2.0 with LLVM exceptions.
