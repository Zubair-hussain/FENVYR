# Clang's refactoring engine: Refactoring Options

Refactoring options are values that affect a refactoring operation and are
specified either using command-line options or another client-specific
mechanism. Options should be created using a class that derives either from
the `OptionalRequiredOption` or `RequiredRefactoringOption`. The following
example shows how one can created a required string option that corresponds to
the `-new-name` command-line option in clang-refactor:

```c++
class NewNameOption : public RequiredRefactoringOption<std::string> {
public:
  StringRef getName() const override { return "new-name"; }
  StringRef getDescription() const override {
    return "The new name to change the symbol to";
  }
};
```

The option that's shown in the example above can then be used to create
a requirement for a refactoring rule using a requirement like
`OptionRequirement`:

```c++
createRefactoringActionRule<RenameOccurrences>(
  ...,
  OptionRequirement<NewNameOption>())
);
```

% FIXME: Editor Bindings section

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/RefactoringEngine.html. Licence: Apache-2.0 with LLVM exceptions.
