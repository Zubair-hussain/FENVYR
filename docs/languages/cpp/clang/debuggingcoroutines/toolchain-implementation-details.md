# Debugging C++ Coroutines: Toolchain Implementation Details

This section covers the ABI as well as additional compiler-specific behavior.
The ABI is followed by all compilers, on all major systems, including Windows,
Linux, and macOS. Different compilers emit different debug information, though.

### Ramp, resume and destroy functions

Every coroutine is split into three parts:

- The ramp function allocates the coroutine frame and initializes it, usually
  copying over all variables into the coroutine frame
- The resume function continues the coroutine from its previous suspension point
- The destroy function destroys and deallocates the coroutine frame
- The cleanup function destroys the coroutine frame but does not deallocate it.
  It is used when the coroutine's allocation was elided thanks to
  [Heap Allocation Elision (HALO)](https://www.open-std.org/JTC1/SC22/WG21/docs/papers/2018/p0981r0.html)

The ramp function is called by the coroutine's caller, and available under the
original function name used in the C++ source code. The resume function is
called via `std::coroutine_handle::resume`. The destroy function is called
via `std::coroutine_handle::destroy`.

Information between the three functions is passed via the coroutine frame, a
compiler-synthesized struct that contains all necessary internal state. The
resume function knows where to resume execution by reading the suspension point
index from the coroutine frame. Similarly, the destroy function relies on the
suspension point index to know which variables are currently in scope and need
to be destructed.

Usually, the destroy function calls all destructors and deallocates the
coroutine frame. When a coroutine frame was elided thanks to HALO, only the
destructors need to be called, but the coroutine frame must not be deallocated.
In those cases, the cleanup function is used instead of the destroy function.

For coroutines allocated with `[[clang::coro_await_elidable]]`, clang also
generates a `.noalloc` variant of the ramp function, which does not allocate
the coroutine frame by itself, but instead expects the caller to allocate the
coroutine frame and pass it to the ramp function.

When trying to intercept all creations of new coroutines in the debugger, you
hence might have to set breakpoints in the ramp function and its `.noalloc`
variant.

### Artificial `__promise` and `__coro_frame` variables

Inside all coroutine functions, clang / LLVM synthesize a `__promise` and
`__coro_frame` variable. These variables are used to store the coroutine's
state. When inside the coroutine function, those can be used to directly
inspect the promise and the coroutine frame of the own function.

### The ABI of a coroutine

A `std::coroutine_handle` essentially only holds a pointer to a coroutine
frame. It resembles the following struct:

```c++
template<typename promise_type>
struct coroutine_handle {
  void* __coroutine_frame = nullptr;
};
```

The structure of coroutine frames is defined as

```c++
struct my_coroutine_frame {
  void (*__resume)(coroutine_frame*); // function pointer to the `resume` function
  void (*__destroy)(coroutine_frame*); // function pointer to the `destroy` function
  promise_type promise; // the corresponding `promise_type`
  ... // Internal coroutine state
}
```

For each coroutine, the compiler synthesizes a different coroutine type,
storing all necessary internal state. The actual coroutine type is type-erased
behind the `std::coroutine_handle`.

However, all coroutine frames always contain the `resume` and `destroy`
functions as their first two members. As such, we can read the function
pointers from the coroutine frame and then obtain the function's name from its
address.

The promise is guaranteed to be at a 16-byte offset from the coroutine frame.
If we have a coroutine handle at address 0x416eb0, we can hence reinterpret-cast
the promise as follows:

```text
print (task::promise_type)*(0x416eb0+16)
```

### Implementation in clang / LLVM

The C++ Coroutines feature in the Clang compiler is implemented in two parts of
the compiler. Semantic analysis is performed in Clang, and coroutine
construction and optimization take place in the LLVM middle-end.

For each coroutine function, the frontend generates a single corresponding
LLVM-IR function. This function uses special `llvm.coro.suspend` intrinsics
to mark the suspension points of the coroutine. The middle end first optimizes
this function and applies, e.g., constant propagation across the whole,
non-split coroutine.

CoroSplit then splits the function into ramp, resume and destroy functions.
This pass also moves stack-local variables which are alive across suspension
points into the coroutine frame. Most of the heavy lifting to preserve debugging
information is done in this pass. This pass needs to rewrite all variable
locations to point into the coroutine frame.

Afterwards, a couple of additional optimizations are applied before code
gets emitted, but none of them are really interesting regarding debugging
information.

For more details on the IR representation of coroutines and the relevant
optimization passes, see [Coroutines in LLVM](https://llvm.org/docs/Coroutines.html).

Emitting debug information inside `CoroSplit` forces us to generate
insufficient debugging information. Usually, the compiler generates debug
information in the frontend, as debug information is highly language specific.
However, this is not possible for coroutine frames because the frames are
constructed in the LLVM middle-end.

To mitigate this problem, the LLVM middle end attempts to generate some debug
information, which is unfortunately incomplete, since much of the
language-specific information is missing in the middle end.

### Devirtualization of coroutine handles

Figuring out the promise type and the coroutine frame type of a coroutine
handle requires inspecting the `resume` and `destroy` function pointers.
There are two possible approaches to do so:

1. clang always names the type by appending `.coro_frame_ty` to the
   linkage name of the ramp function.
2. Both clang and GCC add the function-local `__promise` and
   `__coro_frame` variables to the resume and destroy functions.
   We can lookup their types and thereby get the types of promise
   and coroutine frame.

In general, the second approach is preferred, as it is more portable.

To do so, we look up the types in the destroy function and not the resume function
because the resume function pointer will be set to a `nullptr` as soon as a
coroutine reaches its final suspension point. If we used the resume function,
devirtualization would hence fail for all coroutines that have reached their final
suspension point.

LLDB comes with devirtualization support out of the box, as part of the
pretty-printer for `std::coroutine_handle`. For GDB, a similar pretty-printer
is provided by the `gdb-script`.

### Interpreting the coroutine frame in optimized builds

The `__coro_frame` variable usually refers to the coroutine frame of an
*in-flight* coroutine. This means the coroutine is currently executing.
However, the compiler only guarantees the coroutine frame to be in a consistent
state while the coroutine is suspended. As such, the variables inside the
`__coro_frame` variable might be outdated, particularly when optimizations
are enabled.

Furthermore, when optimizations are enabled, the compiler will layout the
coroutine frame more aggressively. Unused values are optimized out, and the
state will usually contain only the minimal information required to reconstruct
the coroutine's state.

clang / LLVM usually use variables like `__int_32_0` to represent this
optimized storage. Those values usually do not directly correspond to variables
in the source code.

When compiling the program

```c++
static task coro_task(int v) {
  int a = v;
  co_await some_other_task();
  a++; // __int_32_0 is 43 here
  std::cout << a << "\n";
  a++; // __int_32_0 is still 43 here
  std::cout << a << "\n";
  a++; // __int_32_0 is still 43 here!
  std::cout << a << "\n";
  co_await some_other_task();
  a++; // __int_32_0 is still 43 here!!
  std::cout << a << "\n";
  a++; // Why is __int_32_0 still 43 here?
  std::cout << a << "\n";
}
```

clang creates a single entry `__int_32_0` in the coroutine state.

Intuitively, one might assume that `__int_32_0` represents the value of the
local variable `a`. However, inspecting `__int_32_0` in the debugger while
single-stepping will reveal that the value of `__int_32_0` stays constant,
despite `a` being frequently incremented.

While this might be surprising, this is a result of the optimizer recognizing
that it can eliminate most of the load/store operations.
The above code is optimized to the equivalent of:

```c++
static task coro_task(int v) {
  store v into __int_32_0 in the frame
  co_await await_counter{};
  a = load __int_32_0
  std::cout << a+1 << "\n";
  std::cout << a+2 << "\n";
  std::cout << a+3 << "\n";
  co_await await_counter{};
  a = load __int_32_0
  std::cout << a+4 << "\n";
  std::cout << a+5 << "\n";
}
```

It should now be obvious why the value of `__int_32_0` remains unchanged
throughout the function. It is important to recognize that `__int_32_0` does
not directly correspond to `a`, but is instead a variable generated to assist
the compiler in code generation. The variables in an optimized coroutine frame
should not be thought of as directly representing the variables in the C++
source.

### Mapping suspension point indices to source code locations

To aid in mapping a `__coro_index` back to a source code location, clang 21.0
and newer emit special, compiler-generated labels for the suspension points.

In gdb, we can use the `info line` command to get the source code location of
the suspension point.

```
(gdb) info line -function coro_task -label __coro_resume_2
Line 45 of "llvm-example.cpp" starts at address 0x1b1b <_ZL9coro_taski.resume+555> and ends at 0x1b46 <_ZL9coro_taski.resume+598>.
Line 45 of "llvm-example.cpp" starts at address 0x201b <_ZL9coro_taski.destroy+555> and ends at 0x2046 <_ZL9coro_taski.destroy+598>.
Line 45 of "llvm-example.cpp" starts at address 0x253b <_ZL9coro_taski.cleanup+555> and ends at 0x2566 <_ZL9coro_taski.cleanup+598>.
```

LLDB does not support looking up labels, yet. For this reason, LLDB's pretty-printer
does not show the exact line number of the suspension point.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/DebuggingCoroutines.html. Licence: Apache-2.0 with LLVM exceptions.
