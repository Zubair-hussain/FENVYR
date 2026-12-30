# Triple-Slash Directives: /// <reference no-default-lib="true"/>

This directive marks a file as a _default library_.
You will see this comment at the top of `lib.d.ts` and its different variants.

This directive instructs the compiler to _not_ include the default library (i.e. `lib.d.ts`) in the compilation.
The impact here is similar to passing [`noLib`](/tsconfig#noLib) on the command line.

Also note that when passing [`skipDefaultLibCheck`](/tsconfig#skipDefaultLibCheck), the compiler will only skip checking files with `/// <reference no-default-lib="true"/>`.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Triple-Slash Directives.html. Licence: CC BY 4.0, code MIT.
