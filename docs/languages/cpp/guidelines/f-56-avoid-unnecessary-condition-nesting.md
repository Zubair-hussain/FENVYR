# F.56: Avoid unnecessary condition nesting

##### Reason

Shallow nesting of conditions makes the code easier to follow. It also makes the intent clearer.
Strive to place the essential code at outermost scope, unless this obscures intent.

##### Example

Use a guard-clause to take care of exceptional cases and return early.

    // Bad: Deep nesting
    void foo() {
        ...
        if (x) {
            computeImportantThings(x);
        }
    }

    // Bad: Still a redundant else.
    void foo() {
        ...
        if (!x) {
            return;
        }
        else {
            computeImportantThings(x);
        }
    }

    // Good: Early return, no redundant else
    void foo() {
        ...
        if (!x)
            return;

        computeImportantThings(x);
    }

##### Example

    // Bad: Unnecessary nesting of conditions
    void foo() {
        ...
        if (x) {
            if (y) {
                computeImportantThings(x);
            }
        }
    }

    // Good: Merge conditions + return early
    void foo() {
        ...
        if (!(x && y))
            return;

        computeImportantThings(x);
    }

##### Enforcement

Flag a redundant `else`.
Flag a function whose body is simply a conditional statement enclosing a block.

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
