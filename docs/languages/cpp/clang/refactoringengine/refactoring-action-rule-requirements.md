# Clang's refactoring engine: Refactoring Action Rule Requirements

A refactoring action rule requirement is a value whose type derives from the
`RefactoringActionRuleRequirement` class. The type must define an
`evaluate` member function that returns a value of type `Expected<...>`.
When a requirement value is used as an argument to
`createRefactoringActionRule`, that value is evaluated during the initiation
of the action rule. The evaluated result is then passed to the rule's
constructor unless the evaluation produced an error. For example, the
`DeleteSelectedRange` sample rule that's defined in the previous section
will be evaluated using the following steps:

1. `SourceRangeSelectionRequirement`'s `evaluate` member function will be
   called first. It will return an `Expected<SourceRange>`.
2. If the return value is an error the initiation will fail and the error
   will be reported to the client. Note that the client may not report the
   error to the user.
3. Otherwise the source range return value will be used to construct the
   `DeleteSelectedRange` rule. The rule will then be invoked as the initiation
   succeeded (all requirements were evaluated successfully).

The same series of steps applies to any refactoring rule. Firstly, the engine
will evaluate all of the requirements. Then it will check if these requirements
are satisfied (they should not produce an error). Then it will construct the
rule and invoke it.

The separation of requirements, their evaluation and the invocation of the
refactoring action rule allows the refactoring clients to:

- Disable refactoring action rules whose requirements are not supported.
- Gather the set of options and define a command-line / visual interface
  that allows users to input these options without ever invoking the
  action.

### Selection Requirements

The refactoring rule requirements that require some form of source selection
are listed below:

- `SourceRangeSelectionRequirement` evaluates to a source range when the
  action is invoked with some sort of selection. This requirement should be
  satisfied when a refactoring is initiated in an editor, even when the user
  has not selected anything (the range will contain the cursor's location in
  that case).

% FIXME: Future selection requirements

% FIXME: Maybe mention custom selection requirements?

### Other Requirements

There are several other requirements types that can be used when creating
a refactoring rule:

- The `RefactoringOptionsRequirement` requirement is an abstract class that
  should be subclassed by requirements working with options. The more
  concrete `OptionRequirement` requirement is a simple implementation of the
  aforementioned class that returns the value of the specified option when
  it's evaluated. The next section talks more about refactoring options and
  how they can be used when creating a rule.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/RefactoringEngine.html. Licence: Apache-2.0 with LLVM exceptions.
