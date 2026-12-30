# Clang Language Extensions: Extensions for controlling atomic code generation

The `[[clang::atomic]]` statement attribute enables users to control how
atomic operations are lowered in LLVM IR by conveying additional metadata to
the backend. The primary goal is to allow users to specify certain options,
like whether the affected atomic operations might be used with specific types of memory or
whether to ignore denormal mode correctness in floating-point operations,
without affecting the correctness of code that does not rely on these properties.

In LLVM, lowering of atomic operations (e.g., `atomicrmw`) can differ based
on the target's capabilities. Some backends support native atomic instructions
only for certain operation types or alignments, or only in specific memory
regions. Likewise, floating-point atomic instructions may or may not respect
IEEE denormal requirements. When the user is unconcerned about denormal-mode
compliance (for performance reasons) or knows that certain atomic operations
will not be performed on a particular type of memory, extra hints are needed to
tell the backend how to proceed.

A classic example is an architecture where floating-point atomic add does not
fully conform to IEEE denormal-mode handling. If the user does not mind ignoring
that aspect, they would prefer to emit a faster hardware atomic instruction,
rather than a fallback or CAS loop. Conversely, on certain GPUs (e.g., AMDGPU),
memory accessed via PCIe may only support a subset of atomic operations. To ensure
correct and efficient lowering, the compiler must know whether the user needs
the atomic operations to work with that type of memory.

The allowed atomic attribute values are now `remote_memory`, `fine_grained_memory`,
and `ignore_denormal_mode`, each optionally prefixed with `no_`. The meanings
are as follows:

- `remote_memory` means atomic operations may be performed on remote
  memory, i.e., memory accessed through off-chip interconnects (e.g., PCIe).
  On ROCm platforms using HIP, remote memory refers to memory accessed via
  PCIe and is subject to specific atomic operation support. See
  [ROCm PCIe Atomics](https://rocm.docs.amd.com/en/latest/conceptual/pcie-atomics.html) for further details. Prefixing with `no_remote_memory` indicates that
  atomic operations should not be performed on remote memory.
- `fine_grained_memory` means atomic operations may be performed on fine-grained
  memory, i.e., memory regions that support fine-grained coherence, where updates to
  memory are visible to other parts of the system even while modifications are ongoing.
  For example, in HIP, fine-grained coherence ensures that host and device share
  up-to-date data without explicit synchronization (see
  [HIP Definition](https://rocm.docs.amd.com/projects/HIP/en/docs-6.3.3/how-to/hip_runtime_api/memory_management/coherence_control.html#coherence-control)).
  Similarly, OpenCL 2.0 provides fine-grained synchronization in shared virtual memory
  allocations, allowing concurrent modifications by host and device (see
  [OpenCL 2.0 Overview](https://www.intel.com/content/www/us/en/developer/articles/technical/opencl-20-shared-virtual-memory-overview.html)).
  Prefixing with `no_fine_grained_memory` indicates that atomic operations should not
  be performed on fine-grained memory.
- `ignore_denormal_mode` means that atomic operations are allowed to ignore
  correctness for denormal mode in floating-point operations, potentially improving
  performance on architectures that handle denormals inefficiently. The negated form,
  if specified as `no_ignore_denormal_mode`, would enforce strict denormal mode
  correctness.

Any unspecified option is inherited from the global defaults, which can be set
by a compiler flag or the target's built-in defaults.

Within the same atomic attribute, duplicate and conflicting values are accepted,
and the last of any conflicting values wins. Multiple atomic attributes are
allowed for the same compound statement, and the last atomic attribute wins.

Without any atomic metadata, LLVM IR defaults to conservative settings for
correctness: atomic operations enforce denormal mode correctness and are assumed
to potentially use remote and fine-grained memory (i.e., the equivalent of
`remote_memory`, `fine_grained_memory`, and `no_ignore_denormal_mode`).

The attribute may be applied only to a compound statement and looks like:

```c++
[[clang::atomic(remote_memory, fine_grained_memory, ignore_denormal_mode)]]
{
    // Atomic instructions in this block carry extra metadata reflecting
    // these user-specified options.
}
```

A new compiler option now globally sets the defaults for these atomic-lowering
options. The command-line format has changed to:

```console
$ clang -fatomic-remote-memory -fno-atomic-fine-grained-memory -fatomic-ignore-denormal-mode file.cpp
```

Each option has a corresponding flag:
`-fatomic-remote-memory` / `-fno-atomic-remote-memory`,
`-fatomic-fine-grained-memory` / `-fno-atomic-fine-grained-memory`,
and `-fatomic-ignore-denormal-mode` / `-fno-atomic-ignore-denormal-mode`.

Code using the `[[clang::atomic]]` attribute can then selectively override
the command-line defaults on a per-block basis. For instance:

```c++
// Suppose the global defaults assume:
//   remote_memory, fine_grained_memory, and no_ignore_denormal_mode
// (for conservative correctness)

void example() {
    // Locally override the settings: disable remote_memory and enable
    // fine_grained_memory.
    [[clang::atomic(no_remote_memory, fine_grained_memory)]]
    {
        // In this block:
        //   - Atomic operations are not performed on remote memory.
        //   - Atomic operations are performed on fine-grained memory.
        //   - The setting for denormal mode remains as the global default
        //     (typically no_ignore_denormal_mode, enforcing strict denormal mode correctness).
        // ...
    }
}
```

Function bodies do not accept statement attributes, so this will not work:

```c++
void func() [[clang::atomic(remote_memory)]] {  // Wrong: applies to function type
}
```

Use the attribute on a compound statement within the function:

```c++
void func() {
    [[clang::atomic(remote_memory)]]
    {
        // Atomic operations in this block carry the specified metadata.
    }
}
```

The `[[clang::atomic]]` attribute affects only the code generation of atomic
instructions within the annotated compound statement. Clang attaches target-specific
metadata to those atomic instructions in the emitted LLVM IR to guide backend lowering.
This metadata is fixed at the Clang code generation phase and is not modified by later
LLVM passes (such as function inlining).

For example, consider:

```cpp
inline void func() {
  [[clang::atomic(remote_memory)]]
  {
    // Atomic instructions lowered with metadata.
  }
}

void foo() {
  [[clang::atomic(no_remote_memory)]]
  {
    func(); // Inlined by LLVM, but the metadata from 'func()' remains unchanged.
  }
}
```

Although current usage focuses on AMDGPU, the mechanism is general. Other
backends can ignore or implement their own responses to these flags if desired.
If a target does not understand or enforce these hints, the IR remains valid,
and the resulting program is still correct (although potentially less optimized
for that user's needs).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
