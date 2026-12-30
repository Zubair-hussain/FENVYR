# Command Line Usage: scan-build and CodeChecker: Machine-readable output

For a direct analysis of a source file, the `clang` driver can write a SARIF report:

```console
$ clang --analyze --analyzer-output sarif -o report.sarif source.c
```

`--analyzer-output` selects the report format.
The available formats are `html`, `plist`, `plist-multi-file`, `plist-html`, `sarif`, `sarif-html`, and `text`.
`sarif` writes a SARIF JSON report to the path specified by `-o`; `sarif-html` also creates HTML files for interactive inspection.
The default format is `plist`.

This direct form analyzes a translation unit.
For project-wide analysis, use a tool such as scan-build or CodeChecker to drive the individual compiler invocations.
`scan-build` can emit a SARIF report for each analyzed translation unit with its `-sarif` option:

```console
$ scan-build -sarif -o reports make
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/CommandLineUsage.html. Licence: Apache-2.0 with LLVM exceptions.
