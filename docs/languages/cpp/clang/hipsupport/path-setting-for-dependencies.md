# HIP Support: Path Setting for Dependencies

Compiling a HIP program depends on the HIP runtime and device library. The paths to the HIP runtime and device libraries
can be specified either using compiler options or environment variables. The paths can also be set through the ROCm path
if they follow the ROCm installation directory structure.

### Order of Precedence for HIP Path

1. `--hip-path` compiler option
2. `HIP_PATH` environment variable *(use with caution)*
3. `--rocm-path` compiler option
4. `ROCM_PATH` environment variable *(use with caution)*
5. Default automatic detection (relative to Clang or at the default ROCm installation location)

### Order of Precedence for Device Library Path

1. `--hip-device-lib-path` compiler option
2. `HIP_DEVICE_LIB_PATH` environment variable *(use with caution)*
3. `--rocm-path` compiler option
4. `ROCM_PATH` environment variable *(use with caution)*
5. Default automatic detection (relative to Clang or at the default ROCm installation location)

**Note:** We recommend using the compiler options as the primary method for specifying these paths. While the environment variables `ROCM_PATH`, `HIP_PATH`, and `HIP_DEVICE_LIB_PATH` are supported, their use can lead to implicit dependencies that might cause issues in the long run. Use them with caution.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
