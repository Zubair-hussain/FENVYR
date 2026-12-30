# Clang Offload Bundler: Archive Unbundling

Unbundling of a heterogeneous device archive (HDA) is done to create device-specific
archives. HDA is in a format compatible with GNU `ar` utility and contains a
collection of bundled device binaries where each bundle file will contain
device binaries for a host and one or more targets. The output device-specific
archive is in a format compatible with GNU `ar` utility and contains a
collection of device binaries for a specific target.

```
Heterogeneous Device Archive, HDA = {F1.X, F2.X, ..., FN.Y}
where, Fi = Bundle{Host-DeviceBinary, T1-DeviceBinary, T2-DeviceBinary, ...,
                   Tm-DeviceBinary},
       Ti = {Target i, qualified using Bundle Entry ID},
       X/Y = \*.bc for AMDGPU and \*.cubin for NVPTX

Device Specific Archive, DSA(Tk) = {F1-Tk-DeviceBinary.X, F2-Tk-DeviceBinary.X, ...
                                    FN-Tk-DeviceBinary.Y}
where, Fi-Tj-DeviceBinary.X represents device binary of i-th bundled device
binary file for target Tj.
```

The clang-offload-bundler extracts compatible device binaries for a given target
from the bundled device binaries in a heterogeneous device archive and creates
a target-specific device archive without bundling.

The clang-offload-bundler determines whether a device binary is compatible
with a target by comparing bundle IDs. Two bundle IDs are considered
compatible if:

- Their offload kinds are the same
- Their target triples are the same
- Their Target IDs are the same

### Creating a Heterogeneous Device Archive

1. Compile source file(s) to generate object file(s)

   ```
   clang -O2 -fopenmp -fopenmp-targets=amdgcn-amd-amdhsa,amdgcn-amd-amdhsa,\
      nvptx64-nvidia-cuda, nvptx64-nvidia-cuda \
     -Xopenmp-target=amdgcn-amd-amdhsa -march=gfx906:sramecc-:xnack+ \
     -Xopenmp-target=amdgcn-amd-amdhsa -march=gfx906:sramecc+:xnack+ \
     -Xopenmp-target=nvptx64-nvidia-cuda -march=sm_70 \
     -Xopenmp-target=nvptx64-nvidia-cuda -march=sm_80 \
     -c func_1.c -o func_1.o

   clang -O2 -fopenmp -fopenmp-targets=amdgcn-amd-amdhsa,amdgcn-amd-amdhsa,
     nvptx64-nvidia-cuda, nvptx64-nvidia-cuda \
     -Xopenmp-target=amdgcn-amd-amdhsa -march=gfx906:sramecc-:xnack+ \
     -Xopenmp-target=amdgcn-amd-amdhsa -march=gfx906:sramecc+:xnack+ \
     -Xopenmp-target=nvptx64-nvidia-cuda -march=sm_70 \
     -Xopenmp-target=nvptx64-nvidia-cuda -march=sm_80 \
     -c func_2.c -o func_2.o
   ```

2. Create a heterogeneous device archive by combining all the object file(s)

   ```
   llvm-ar cr libFatArchive.a func_1.o func_2.o
   ```

### Extracting a Device Specific Archive

UnbundleArchive takes a heterogeneous device archive file (".a") as input
containing bundled device binary files, and a list of offload targets (not
host), and extracts the device binaries into a new archive file for each
offload target. Each resulting archive file contains all device binaries
compatible with that particular offload target. Compatibility between a
device binary in HDA and a target is based on the compatibility between their
bundle entry IDs as defined in `compatibility-bundle-entry-id`.

The following cases may arise during compatibility testing:

- A binary is compatible with one or more targets: Insert the binary into the
  device-specific archive of each compatible target.
- A binary is not compatible with any target: Skip the binary.
- One or more binaries are compatible with a target: Insert all binaries into
  the device-specific archive of the target. The insertion need not be ordered.
- No binary is compatible with a target: If `allow-missing-bundles` option is
  present then create an empty archive for the target. Otherwise, produce an
  error without creating an archive.

The created archive file does not contain an index of the symbols and device
binary files are named as `<Parent Bundle Name>-<DeviceBinary's TargetID>`,
with ':' replaced with `_`.

### Usage

```
clang-offload-bundler --unbundle --inputs=libFatArchive.a -type=a \
 -targets=openmp-amdgcn-amdhsa-gfx906:sramecc+:xnack+, \
          openmp-amdgcn-amdhsa-gfx908:sramecc-:xnack+  \
 -outputs=devicelib-gfx906.a,deviceLib-gfx908.a
```

### Additional Options while Archive Unbundling

**-allow-missing-bundles**

: Create an empty archive file if no compatible device binary is found.

**-check-input-archive**

: Check if input heterogeneous device archive follows rules for composition
  as defined in `code-object-composition` before creating device-specific
  archive(s).

**-debug-only=CodeObjectCompatibility**

: Verbose printing of matched/unmatched comparisons between bundle entry id of
  a device binary from HDA and bundle entry ID of a given target processor
  (see `compatibility-bundle-entry-id`).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangOffloadBundler.html. Licence: Apache-2.0 with LLVM exceptions.
