# Clang Language Extensions: OpenCL Features

Clang supports internal OpenCL extensions documented below.

### `__cl_clang_bitfields`

With this extension it is possible to enable bitfields in structs
or unions using the OpenCL extension pragma mechanism detailed in
[the OpenCL Extension Specification, section 1.2](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_Ext.html#extensions-overview).

Use of bitfields in OpenCL kernels can result in reduced portability as struct
layout is not guaranteed to be consistent when compiled by different compilers.
If structs with bitfields are used as kernel function parameters, it can result
in incorrect functionality when the layout is different between the host and
device code.

**Example of Use**:

```c++
#pragma OPENCL EXTENSION __cl_clang_bitfields : enable
struct with_bitfield {
  unsigned int i : 5; // compiled - no diagnostic generated
};

#pragma OPENCL EXTENSION __cl_clang_bitfields : disable
struct without_bitfield {
  unsigned int i : 5; // error - bitfields are not supported
};
```

### `__cl_clang_function_pointers`

With this extension it is possible to enable various language features that
are relying on function pointers using regular OpenCL extension pragma
mechanism detailed in [the OpenCL Extension Specification,
section 1.2](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_Ext.html#extensions-overview).

In C++ for OpenCL this also enables:

- Use of member function pointers;
- Unrestricted use of references to functions;
- Virtual member functions.

Such functionality is not conformant and does not guarantee to compile
correctly in any circumstances. It can be used if:

- the kernel source does not contain call expressions to (member-) function
  pointers, or virtual functions. For example, this extension can be used in
  metaprogramming algorithms to be able to specify/detect types generically.
- the generated kernel binary does not contain indirect calls because they
  are eliminated using compiler optimizations e.g., devirtualization.
- the selected target supports the function pointer like functionality e.g.
  most CPU targets.

**Example of Use**:

```c++
#pragma OPENCL EXTENSION __cl_clang_function_pointers : enable
void foo()
{
  void (*fp)(); // compiled - no diagnostic generated
}

#pragma OPENCL EXTENSION __cl_clang_function_pointers : disable
void bar()
{
  void (*fp)(); // error - pointers to function are not allowed
}
```

### `__cl_clang_variadic_functions`

With this extension it is possible to enable variadic arguments in functions
using regular OpenCL extension pragma mechanism detailed in [the OpenCL
Extension Specification, section 1.2](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_Ext.html#extensions-overview).

This is not conformant behavior and it can only be used portably when the
functions with variadic prototypes do not get generated in binary e.g., the
variadic prototype is used to specify a function type with any number of
arguments in metaprogramming algorithms in C++ for OpenCL.

This extension can also be used when the kernel code is intended for targets
supporting the variadic arguments e.g., majority of CPU targets.

**Example of Use**:

```c++
#pragma OPENCL EXTENSION __cl_clang_variadic_functions : enable
void foo(int a, ...); // compiled - no diagnostic generated

#pragma OPENCL EXTENSION __cl_clang_variadic_functions : disable
void bar(int a, ...); // error - variadic prototype is not allowed
```

### `__cl_clang_non_portable_kernel_param_types`

With this extension it is possible to enable the use of some restricted types
in kernel parameters specified in [C++ for OpenCL v1.0 s2.4](https://www.khronos.org/opencl/assets/CXX_for_OpenCL.html#kernel_function).
The restrictions can be relaxed using regular OpenCL extension pragma mechanism
detailed in [the OpenCL Extension Specification, section 1.2](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_Ext.html#extensions-overview).

This is not a conformant behavior and it can only be used when the
kernel arguments are not accessed on the host side or the data layout/size
between the host and device is known to be compatible.

**Example of Use**:

```c++
// Plain Old Data type.
struct Pod {
  int a;
  int b;
};

// Not POD type because of the constructor.
// Standard layout type because there is only one access control.
struct OnlySL {
  int a;
  int b;
  OnlySL() : a(0), b(0) {}
};

// Not standard layout type because of two different access controls.
struct NotSL {
  int a;
private:
  int b;
};

#pragma OPENCL EXTENSION __cl_clang_non_portable_kernel_param_types : enable
kernel void kernel_main(
  Pod a,

  OnlySL b,
  global NotSL *c,
  global OnlySL *d
);
#pragma OPENCL EXTENSION __cl_clang_non_portable_kernel_param_types : disable
```

### `__cl_clang_function_scope_local_variables`

This extension allows declaring variables in the local address space within
function scope, including non-kernel functions or nested scopes within a kernel,
using regular OpenCL extension pragma mechanism detailed in [the OpenCL
Extension Specification, section 1.2](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_Ext.html#extensions-overview).

This relaxes the [Declaration Scopes and Variable Types](https://registry.khronos.org/OpenCL/specs/3.0-unified/html/OpenCL_C.html#_usage_for_declaration_scopes_and_variable_types)
rule that limits local-address-space variable declarations to the outermost
compound statement inside the body of the kernel function.

To expose static local allocations at kernel scope, targets can either force-
inline non-kernel functions that declare local memory or pass a kernel-allocated
local buffer to those functions via an implicit argument.

```c++
#pragma OPENCL EXTENSION __cl_clang_function_scope_local_variables : enable
kernel void kernel1(...)
{
  {
    local float a; // compiled - no diagnostic generated
  }
}
void foo()
{
  local float c; // compiled - no diagnostic generated
}

#pragma OPENCL EXTENSION __cl_clang_function_scope_local_variables : disable
kernel void kernel2(...)
{
  {
    local float a; // error - variables in the local address space can only be declared in the outermost scope of a kernel function
  }
}
void bar()
{
  local float c; // error - non-kernel function variable cannot be declared in local address space
}
```

### Remove address space builtin function

`__remove_address_space` allows to derive types in C++ for OpenCL
that have address space qualifiers removed. This utility only affects
address space qualifiers, therefore, other type qualifiers such as
`const` or `volatile` remain unchanged.

**Example of Use**:

```c++
template<typename T>
void foo(T *par){
  T var1; // error - local function variable with global address space
  __private T var2; // error - conflicting address space qualifiers
  __private __remove_address_space<T>::type var3; // var3 is __private int
}

void bar(){
  __global int* ptr;
  foo(ptr);
}
```

### Legacy 1.x atomics with generic address space

Clang allows the use of atomic functions from the OpenCL 1.x standards
with the generic address space pointer in C++ for OpenCL mode.

This is a non-portable feature and might not be supported by all
targets.

**Example of Use**:

```c++
void foo(__generic volatile unsigned int* a) {
  atomic_add(a, 1);
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
