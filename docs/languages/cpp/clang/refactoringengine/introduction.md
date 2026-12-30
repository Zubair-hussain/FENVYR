# Clang's refactoring engine: Introduction

Clang's refactoring engine defines a set refactoring actions that implement
a number of different source transformations. The `clang-refactor`
command-line tool can be used to perform these refactorings. Certain
refactorings are also available in other clients like text editors and IDEs.

A refactoring action is a class that defines a list of related refactoring
operations (rules). These rules are grouped under a common umbrella - a single
`clang-refactor` command. In addition to rules, the refactoring action
provides the action's command name and description to `clang-refactor`.
Each action must implement the `RefactoringAction` interface. Here's an
outline of a `local-rename` action:

```c++
class LocalRename final : public RefactoringAction {
public:
  StringRef getCommand() const override { return "local-rename"; }

  StringRef getDescription() const override {
    return "Finds and renames symbols in code with no indexer support";
  }

  RefactoringActionRules createActionRules() const override {
    ...
  }
};
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/RefactoringEngine.html. Licence: Apache-2.0 with LLVM exceptions.
