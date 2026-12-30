# Clang Plugins: Registering a plugin

A plugin is loaded from a dynamic library at runtime by the compiler. To
register a plugin in a library, use `FrontendPluginRegistry::Add<>`:

```c++
static FrontendPluginRegistry::Add<MyPlugin> X("my-plugin-name", "my plugin description");
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangPlugins.html. Licence: Apache-2.0 with LLVM exceptions.
