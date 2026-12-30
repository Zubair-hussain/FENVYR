# HIP Support: Restrictions

We define two modes in which runtime execution can occur:

1. **HMM Mode** - this assumes that the
   [HMM](https://docs.kernel.org/mm/hmm.html) subsystem of the Linux kernel
   is used to provide transparent on-demand paging i.e. memory obtained from a
   system / OS allocator such as via a call to `malloc` or `operator new` is
   directly accessible to the accelerator and it follows the C++ memory model;
2. **Interposition Mode** - this is a fallback mode for cases where transparent
   on-demand paging is unavailable (e.g. in the Windows OS), which means that
   memory must be allocated via an accelerator aware mechanism, and system
   allocated memory is inaccessible for the accelerator.

The following restrictions imposed on user code apply to both modes:

1. Pointers to function, and all associated features, such as e.g. dynamic
   polymorphism, cannot be used (directly or transitively) by the user provided
   callable passed to an algorithm invocation;
2. `static` (except for program-wide unique ones) / `thread` storage
   duration variables cannot be used (directly or transitively) in name by the
   user provided callable;
3. User code must be compiled in `-fgpu-rdc` mode in order for global /
   namespace scope variables / program-wide unique `static` storage duration
   variables to be usable in name by the user provided callable;
4. Only algorithms that are invoked with the `parallel_unsequenced_policy` are
   candidates for offload;
5. Only algorithms that are invoked with iterator arguments that model
   [random_access_iterator](https://en.cppreference.com/w/cpp/iterator/random_access_iterator)
   are candidates for offload;
6. [Exceptions](https://en.cppreference.com/w/cpp/language/exceptions) cannot
   be used by the user provided callable;
7. Dynamic memory allocation (e.g. `operator new`) cannot be used by the user
   provided callable;
8. Selective offload is not possible i.e. it is not possible to indicate that
   only some algorithms invoked with the `parallel_unsequenced_policy` are to
   be executed on the accelerator.

In addition to the above, using **Interposition Mode** imposes the following
additional restrictions:

1. All code that is expected to interoperate has to be recompiled with the
   `--hipstdpar-interpose-alloc` flag i.e. it is not safe to compose libraries
   that have been independently compiled;

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
