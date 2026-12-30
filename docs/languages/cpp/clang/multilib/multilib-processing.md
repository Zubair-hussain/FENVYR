# Multilib: Multilib processing

Clang goes through the following steps to use multilib from a configuration
file:

1. Normalize command line options. Clang can accept the same
   information via different options - for example,
   `--target=arm-none-eabi -march=armv7-m` and
   `--target=armv7m-none-eabi` are equivalent.
   Clang normalizes the command line before passing them to the multilib system.
   To see what flags are emitted for a given set of command line options, use
   the `-print-multi-flags-experimental` command line option
   along with the rest of the options you want to use.
2. Load `multilib.yaml` from sysroot.
3. Generate additional flags. `multilib.yaml` contains a `Mappings` section,
   which specifies how to generate additional flags based on the flags derived
   from command line options. Flags are matched using regular expressions.
   These regular expressions shall use the POSIX extended regular expression
   syntax.
4. Match flags against multilib variants. If the generated flags are a superset
   of the flags specified for a multilib variant then the variant is considered
   a match.
   If more than one variant matches then a toolchain may opt to either use only
   the *last* matching multilib variant, or may use all matching variants,
   thereby `layering` them.
5. Generate `-isystem` and `-L` options. Iterate in reverse order over
   the matching multilib variants, and generate `-isystem` and `-L`
   options based on the multilib variant's directory.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Multilib.html. Licence: Apache-2.0 with LLVM exceptions.
