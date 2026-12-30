# HIP Support: SPIR-V Support on HIPAMD ToolChain

The HIPAMD ToolChain supports targeting
[AMDGCN Flavoured SPIR-V](https://llvm.org/docs/SPIRVUsage.html#target-triples).
The support for SPIR-V in the ROCm and HIPAMD ToolChain is under active
development.

### Compilation Process

When compiling HIP programs with the intent of utilizing SPIR-V, the process
diverges from the traditional compilation flow:

#### Using `--offload-arch=amdgcnspirv`

- **Target Triple**: The `--offload-arch=amdgcnspirv` flag instructs the
  compiler to use the target triple `spirv64-amd-amdhsa`. This approach does
  generates generic AMDGCN SPIR-V which retains architecture specific elements
  without hardcoding them, thus allowing for optimal target specific code to be
  generated at run time, when the concrete target is known.
- **SPIR-V emission**: The program is compiled to LLVM Intermediate
  Representation (IR), which is subsequently lowered into SPIR-V via the SPIR-V
  backend.

  The SPIR-V backend does not currently preserve debug information. Pass
  `-no-use-spirv-backend` on the command line to fall back to the legacy
  translation path, which retains debug information.

- **Clang Offload Bundler**: The resulting SPIR-V is embedded in the Clang
  offload bundler with the bundle ID `hip-spirv64-amd-amdhsa--amdgcnspirv`.

### Architecture Specific Macros

None of the architecture specific `AMDGPU macros` are
defined when targeting SPIR-V. An alternative, more flexible mechanism to enable
doing per target / per feature code selection will be added in the future.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
