# HIP Support: Current Support

At the moment, C++ Standard Parallelism Offload is only available for AMD GPUs,
when the [ROCm](https://rocm.docs.amd.com/en/latest/) stack is used, on the
Linux operating system. Support is synthesised in the following table:

| [Processor](https://llvm.org/docs/AMDGPUUsage.html#amdgpu-processors) | HMM Mode | Interposition Mode |
| ---------------------------------------------------------------------- | -------- | ------------------ |
| GCN GFX9 (Vega)                                                        | YES      | YES                |
| GCN GFX10.1 (RDNA 1)                                                   | *NO*     | YES                |
| GCN GFX10.3 (RDNA 2)                                                   | *NO*     | YES                |
| GCN GFX11 (RDNA 3)                                                     | *NO*     | YES                |
| GCN GFX12 (RDNA 4)                                                     | *NO*     | YES                |

The minimum Linux kernel version for running in HMM mode is 6.4.

The forwarding header is packaged by
[ROCm](https://rocm.docs.amd.com/en/latest/), and is obtainable by installing
the `hipstdpar` packege. The list algorithms that can be offloaded is available
[here](https://github.com/ROCm/roc-stdpar#algorithm-support-status). More
details are available via the dedicated blog
[https://rocm.blogs.amd.com/software-tools-optimization/hipstdpar/README.html](https://rocm.blogs.amd.com/software-tools-optimization/hipstdpar/README.html).

### HIP Specific Elements

1. There is no defined interop with the
   [HIP kernel language](https://rocm.docs.amd.com/projects/HIP/en/latest/reference/kernel_language.html);
   whilst things like using `__device__` annotations might accidentally "work",
   they are not guaranteed to, and thus cannot be relied upon by user code;

   - A consequence of the above is that both bitcode linking and linking
     relocatable object files will "work", but it is not guaranteed to remain
     working or actively tested at the moment; this restriction might be relaxed
     in the future.

2. Combining explicit HIP, CUDA or OpenMP Offload compilation with
   `--hipstdpar` based offloading is not allowed or supported in any way.

3. There is no way to target different accelerators via a standard algorithm
   invocation ([this might be addressed in future C++ standards](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/p2500r1.html));
   an unsafe (per the point above) way of achieving this is to spawn new threads
   and invoke the [hipSetDevice](https://rocm.docs.amd.com/projects/HIP/en/latest/.doxygen/docBin/html/group___device.html#ga43c1e7f15925eeb762195ccb5e063eae)
   interface e.g.:

   ```c++
   int accelerator_0 = ...;
   int accelerator_1 = ...;

   bool multiple_accelerators(const std::vector<int>& u, const std::vector<int>& v) {
     std::atomic<unsigned int> r{0u};

     thread t0{[&]() {
       hipSetDevice(accelerator_0);

       r += std::count(std::execution::par_unseq, std::cbegin(u), std::cend(u), 42);
     }};
     thread t1{[&]() {
       hitSetDevice(accelerator_1);

       r += std::count(std::execution::par_unseq, std::cbegin(v), std::cend(v), 314152)
     }};

     t0.join();
     t1.join();

     return r;
   }
   ```

   Note that this is a temporary, unsafe workaround for a deficiency in the C++
   Standard.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
