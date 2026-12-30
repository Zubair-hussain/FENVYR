# Installing Go from source: Optional environment variables

The Go tools can be customized by environment variables.
None is required by the build, but you may wish to set some
to override the defaults.
Setting these environment variables while running make.bash will set
the default for the newly built tools.
When using the tools, you may override these defaults for a particular
build, as described
by the
go command documentation.

- `$GOROOT`

The root of the Go tree, often `$HOME/go1.X`.
Its value is built into the tree when it is compiled, and
defaults to the parent of the directory where `all.bash` was run.
There is no need to set this unless you want to switch between multiple
local copies of the repository.

- `$GOOS` and `$GOARCH`

The name of the target operating system and compilation architecture.
`$GOOS` defaults to the value of `runtime.GOOS`
in the bootstrap toolchain.
`$GOARCH` defaults to the value
of `$GOHOSTARCH`, described below.

Choices for `$GOOS` are
`android`, `darwin`, `dragonfly`,
`freebsd`, `illumos`, `ios`, `js`,
`linux`, `netbsd`, `openbsd`,
`plan9`, `solaris`, `wasip1`,
and `windows`.

Choices for `$GOARCH` are
`amd64` (64-bit x86, the most mature port),
`386` (32-bit x86), `arm` (32-bit ARM), `arm64` (64-bit ARM),
`ppc64le` (PowerPC 64-bit, little-endian), `ppc64` (PowerPC 64-bit, big-endian),
`mips64le` (MIPS 64-bit, little-endian), `mips64` (MIPS 64-bit, big-endian),
`mipsle` (MIPS 32-bit, little-endian), `mips` (MIPS 32-bit, big-endian),
`s390x` (IBM System z 64-bit, big-endian), and
`wasm` (WebAssembly 32-bit).

The valid combinations of `$GOOS` and `$GOARCH` are:

`$GOOS` `$GOARCH`

`aix` `ppc64`

`android` `386`

`android` `amd64`

`android` `arm`

`android` `arm64`

`darwin` `amd64`

`darwin` `arm64`

`dragonfly` `amd64`

`freebsd` `386`

`freebsd` `amd64`

`freebsd` `arm`

`illumos` `amd64`

`ios` `arm64`

`js` `wasm`

`linux` `386`

`linux` `amd64`

`linux` `arm`

`linux` `arm64`

`linux` `loong64`

`linux` `mips`

`linux` `mipsle`

`linux` `mips64`

`linux` `mips64le`

`linux` `ppc64`

`linux` `ppc64le`

`linux` `riscv64`

`linux` `s390x`

`netbsd` `386`

`netbsd` `amd64`

`netbsd` `arm`

`openbsd` `386`

`openbsd` `amd64`

`openbsd` `arm`

`openbsd` `arm64`

`plan9` `386`

`plan9` `amd64`

`plan9` `arm`

`solaris` `amd64`

`wasip1` `wasm`

`windows` `386`

`windows` `amd64`

`windows` `arm`

`windows` `arm64`

- `$GOHOSTARCH`

The name of the host compilation architecture.
This defaults to the local system's architecture.

Valid choices are the same as for `$GOARCH`, listed above.
The specified values must be compatible with the local system.
For example, you should not set `$GOHOSTARCH` to
`arm` on an x86 system.

- `$GO386` (for `386` only, defaults to `sse2`)

This variable controls how gc implements floating point computations.

- `GO386=softfloat`: use software floating point operations; should support all x86 chips (Pentium MMX or later).

- `GO386=sse2`: use SSE2 for floating point operations; has better performance but only available on Pentium 4/Opteron/Athlon 64 or later.

- `$GOARM` (for `arm` only; default is auto-detected if building
on the target processor, 7 if not)

This sets the ARM floating point co-processor architecture version the run-time
should target. If you are compiling on the target system, its value will be auto-detected.

- `GOARM=5`: use software floating point; when CPU doesn't have VFP co-processor

- `GOARM=6`: use VFPv1 only; default if cross compiling; usually ARM11 or better cores (VFPv2 or better is also supported)

- `GOARM=7`: use VFPv3; usually Cortex-A cores

If in doubt, leave this variable unset, and adjust it if required
when you first run the Go executable.
The GoARM page
on the Go community wiki
contains further details regarding Go's ARM support.

- `$GOARM64` (for `arm64` only;
default is `v8.0`)

This sets the ARM64 architecture version for which to compile.
See the Go wiki
MinimumRequirements page for allowed options.

- `$GOAMD64` (for `amd64` only;
default is `v1`)

This sets the microarchitecture level for which to compile.
Valid values are `v1` (default), `v2`, `v3`,
`v4`.
See the Go wiki
MinimumRequirements page for more information.

- `$GOMIPS` (for `mips` and `mipsle` only)  `$GOMIPS64` (for `mips64` and `mips64le` only)

	These variables set whether to use floating point instructions. Set to "`hardfloat`" to use floating point instructions; this is the default.  Set to "`softfloat`" to use soft floating point.

- `$GOPPC64` (for `ppc64` and `ppc64le` only)

This variable sets the processor level (i.e. Instruction Set Architecture version)
for which the compiler will target. The default is `power8`.

- `GOPPC64=power8`: generate ISA v2.07 instructions

- `GOPPC64=power9`: generate ISA v3.00 instructions

- `$GORISCV64` (for `riscv64` only)

This variable sets the RISC-V user-mode application profile for which to compile. The default is `rva20u64`.

- `GORISCV64=rva20u64`: only use RISC-V extensions that are mandatory in the RVA20U64 profile

- `GORISCV64=rva22u64`: only use RISC-V extensions that are mandatory in the RVA22U64 profile

- `GORISCV64=rva23u64`: only use RISC-V extensions that are mandatory in the RVA23U64 profile

- `$GOWASM` (for `wasm` only)

	This variable is a comma separated list of experimental WebAssembly features that the compiled WebAssembly binary is allowed to use.
	The default is to use no experimental features.

- `GOWASM=satconv`: generate saturating (non-trapping) float-to-int conversions

- `GOWASM=signext`: generate sign-extension operators

Note that `$GOARCH` and `$GOOS` identify the
target environment, not the environment you are running on.
In effect, you are always cross-compiling.
By architecture, we mean the kind of binaries
that the target environment can run:
an x86-64 system running a 32-bit-only operating system
must set `GOARCH` to `386`,
not `amd64`.

To reiterate, none of these variables needs to be set to build,
install, and develop the Go tree.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.
