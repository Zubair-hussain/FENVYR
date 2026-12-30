# Clang's refactoring engine: Refactoring Action Rules

An individual refactoring action is responsible for creating the set of
grouped refactoring action rules that represent one refactoring operation.
Although the rules in one action may have a number of different implementations,
they should strive to produce a similar result. It should be easy for users to
identify which refactoring action produced the result regardless of which
refactoring action rule was used.

The distinction between actions and rules enables the creation of actions
that define a set of different rules that produce similar results. For example,
the "add missing switch cases" refactoring operation typically adds missing
cases to one switch at a time. However, it could be useful to have a
refactoring that works on all switches that operate on a particular enum, as
one could then automatically update all of them after adding a new enum
constant. To achieve that, we can create two different rules that will use one
`clang-refactor` subcommand. The first rule will describe a local operation
that's initiated when the user selects a single switch. The second rule will
describe a global operation that works across translation units and is initiated
when the user provides the name of the enum to clang-refactor (or the user could
select the enum declaration instead). The clang-refactor tool will then analyze
the selection and other options passed to the refactoring action, and will pick
the most appropriate rule for the given selection and other options.

### Rule Types

Clang's refactoring engine supports several different refactoring rules:

- `SourceChangeRefactoringRule` produces source replacements that are applied
  to the source files. Subclasses that choose to implement this rule have to
  implement the `createSourceReplacements` member function. This type of
  rule is typically used to implement local refactorings that transform the
  source in one translation unit only.
- `FindSymbolOccurrencesRefactoringRule` produces a "partial" refactoring
  result: a set of occurrences that refer to a particular symbol. This type
  of rule is typically used to implement an interactive renaming action that
  allows users to specify which occurrences should be renamed during the
  refactoring. Subclasses that choose to implement this rule have to implement
  the `findSymbolOccurrences` member function.

The following set of quick checks might help if you are unsure about the type
of rule you should use:

1. If you would like to transform the source in one translation unit and if
   you don't need any cross-TU information, then the
   `SourceChangeRefactoringRule` should work for you.
2. If you would like to implement a rename-like operation with potential
   interactive components, then `FindSymbolOccurrencesRefactoringRule` might
   work for you.

### How to Create a Rule

Once you determine which type of rule is suitable for your needs you can
implement the refactoring by subclassing the rule and implementing its
interface. The subclass should have a constructor that takes the inputs that
are needed to perform the refactoring. For example, if you want to implement a
rule that simply deletes a selection, you should create a subclass of
`SourceChangeRefactoringRule` with a constructor that accepts the selection
range:

```c++
class DeleteSelectedRange final : public SourceChangeRefactoringRule {
public:
  DeleteSelection(SourceRange Selection) : Selection(Selection) {}

  Expected<AtomicChanges>
  createSourceReplacements(RefactoringRuleContext &Context) override {
    AtomicChange Replacement(Context.getSources(), Selection.getBegin());
    Replacement.replace(Context.getSource,
                        CharSourceRange::getCharRange(Selection), "");
    return { Replacement };
  }
private:
  SourceRange Selection;
};
```

The rule's subclass can then be added to the list of refactoring action's
rules for a particular action using the `createRefactoringActionRule`
function. For example, the class that's shown above can be added to the
list of action rules using the following code:

```c++
RefactoringActionRules Rules;
Rules.push_back(
  createRefactoringActionRule<DeleteSelectedRange>(
        SourceRangeSelectionRequirement())
);
```

The `createRefactoringActionRule` function takes in a list of refactoring
action rule requirement values. These values describe the initiation
requirements that have to be satisfied by the refactoring engine before the
provided action rule can be constructed and invoked. The next section
describes how these requirements are evaluated and lists all the possible
requirements that can be used to construct a refactoring action rule.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/RefactoringEngine.html. Licence: Apache-2.0 with LLVM exceptions.
