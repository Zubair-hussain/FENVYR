# Clang Plugins: Writing a PluginASTAction

The main difference from writing normal `FrontendActions` is that you can
handle plugin command line options. The `PluginASTAction` base class declares
a `ParseArgs` method which you have to implement in your plugin.

```c++
bool ParseArgs(const CompilerInstance &CI,
               const std::vector<std::string>& args) {
  for (unsigned i = 0, e = args.size(); i != e; ++i) {
    if (args[i] == "-some-arg") {
      // Handle the command line argument.
    }
  }
  return true;
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangPlugins.html. Licence: Apache-2.0 with LLVM exceptions.
