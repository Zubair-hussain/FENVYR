# ClangFormatStyleOptions: Configurable Format Style Options

This section lists the supported style options. Value type is specified for
each option. For enumeration types possible values are specified both as a C++
enumeration member (with a prefix, e.g. `LS_Auto`), and as a value usable in
the configuration (without a prefix: `Auto`).

**BasedOnStyle** (`String`) `¶`

: The style used for all options not specifically set in the configuration.

  This option is supported only in the `clang-format` configuration
  (both within `-style='{...}'` and the `.clang-format` file).

  Possible values:

  - `LLVM`
    A style complying with the [LLVM coding standards](https://llvm.org/docs/CodingStandards.html)
  - `Google`
    A style complying with [Google's C++ style guide](https://google.github.io/styleguide/cppguide.html)
  - `Chromium`
    A style complying with [Chromium's style guide](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/styleguide/styleguide.md)
  - `Mozilla`
    A style complying with [Mozilla's style guide](https://firefox-source-docs.mozilla.org/code-quality/coding-style/index.html)
  - `WebKit`
    A style complying with [WebKit's style guide](https://www.webkit.org/coding/coding-style.html)
  - `Microsoft`
    A style complying with [Microsoft's style guide](https://docs.microsoft.com/en-us/visualstudio/ide/editorconfig-code-style-settings-reference)
  - `GNU`
    A style complying with the [GNU coding standards](https://www.gnu.org/prep/standards/standards.html)
  - `InheritParentConfig`
    Not a real style, but allows to use the `.clang-format` file from the
    parent directory (or its parent if there is none). If there is no parent
    file found it falls back to the `fallback` style, and applies the changes
    to that. With this option you can overwrite some parts of your main style
    for your subdirectories. This is also possible through the command line,
    e.g.:
    `--style={BasedOnStyle: InheritParentConfig, ColumnLimit: 20}`
  - `InheritParentConfig=<directory-path>`
    Same as the above except that the inheritance is redirected to
    `<directory-path>`. This is only supported in configuration files.

% START_FORMAT_STYLE_OPTIONS

**AccessModifierOffset** (`Integer`) `clang-format 3.3` `¶`

: The extra indent or outdent of access modifiers, e.g. `public:`.

**AlignAfterOpenBracket** (`Boolean`) `clang-format 3.8` `¶`

: If `true`, horizontally aligns arguments after an open bracket.

  ```c++
  true:                         vs.   false
  someLongFunction(argument1,         someLongFunction(argument1,
                   argument2);            argument2);
  ```

  As of clang-format 22 this option is a bool with the previous
  option of `Align` replaced with `true`, `DontAlign` replaced
  with `false`, and the options of `AlwaysBreak` and `BlockIndent`
  replaced with `true` and with setting of new style options using
  `BreakAfterOpenBracketBracedList`, `BreakAfterOpenBracketFunction`,
  `BreakAfterOpenBracketIf`, `BreakBeforeCloseBracketBracedList`,
  `BreakBeforeCloseBracketFunction`, and `BreakBeforeCloseBracketIf`.

  This applies to round brackets (parentheses), angle brackets and square
  brackets.

**AlignArrayOfStructures** (`ArrayInitializerAlignmentStyle`) `clang-format 13` `¶`

: If not `None`, when using initialization for an array of structs
  aligns the fields into columns.

  As of clang-format 15 this option only applied to arrays with equal
  number of columns per row.

  Possible values:

  - `AIAS_Left` (in configuration: `Left`)
    Align array column and left justify the columns e.g.:

    ```c++
    struct test demo[] =
    {
        {56, 23,    "hello"},
        {-1, 93463, "world"},
        {7,  5,     "!!"   }
    };
    ```

  - `AIAS_Right` (in configuration: `Right`)
    Align array column and right justify the columns e.g.:

    ```c++
    struct test demo[] =
    {
        {56,    23, "hello"},
        {-1, 93463, "world"},
        { 7,     5,    "!!"}
    };
    ```

  - `AIAS_None` (in configuration: `None`)
    Don't align array initializer columns.

**AlignConsecutiveAssignments** (`AlignConsecutiveStyle`) `clang-format 3.8` `¶`

: Style of aligning consecutive assignments.

  `Consecutive` will result in formattings like:

  ```c++
  int a            = 1;
  int somelongname = 2;
  double c         = 3;
  ```

  Nested configuration flags:

  Alignment options.

  They can also be read as a whole for compatibility. The choices are:

  - `None`
  - `Consecutive`
  - `AcrossEmptyLines`
  - `AcrossComments`
  - `AcrossEmptyLinesAndComments`

  For example, to align across empty lines and not across comments, either
  of these work.

  ```c++
  AlignConsecutiveAssignments: AcrossEmptyLines

  AlignConsecutiveAssignments:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: false
  ```

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    #define SHORT_NAME       42
    #define LONGER_NAME      0x007f
    #define EVEN_LONGER_NAME (2)
    #define foo(x)           (x * x)
    #define bar(y, z)        (y + z)

    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int aaaa : 1;
    int b    : 12;
    int ccc  : 8;

    int         aaaa = 12;
    float       b = 23;
    std::string ccc;
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d            = 3;

    false:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d = 3;
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    int d    = 3;
    /* A comment. */
    double e = 4;

    false:
    int d = 3;
    /* A comment. */
    double e = 4;
    ```

  - `bool AlignCompound` Only for `AlignConsecutiveAssignments`.  Whether compound assignments
    like `+=` are aligned along with `=`.

    ```c++
    true:
    a   &= 2;
    bbb  = 2;

    false:
    a &= 2;
    bbb = 2;
    ```

  - `bool AlignFunctionDeclarations` Only for `AlignConsecutiveDeclarations`. Whether function declarations
    are aligned.

    ```c++
    true:
    unsigned int f1(void);
    void         f2(void);
    size_t       f3(void);

    false:
    unsigned int f1(void);
    void f2(void);
    size_t f3(void);
    ```

  - `bool AlignFunctionPointers` Only for `AlignConsecutiveDeclarations`. Whether function pointers are
    aligned.

    ```c++
    true:
    unsigned i;
    int     &r;
    int     *p;
    int      (*f)();

    false:
    unsigned i;
    int     &r;
    int     *p;
    int (*f)();
    ```

  - `bool EnumAssignments` Only for `AlignConsecutiveAssignments`.
    Whether enum assignments are aligned. If `Enabled` is `false`,
    setting this to `true` forces alignment for enum assignments only.
    If `Enabled` is `true`, enum assignments are always aligned.

  - `bool PadOperators` Only for `AlignConsecutiveAssignments`.  Whether short assignment
    operators are left-padded to the same length as long ones in order to
    put all assignment operators to the right of the left hand side.

    ```c++
    true:
    a   >>= 2;
    bbb   = 2;

    a     = 2;
    bbb >>= 2;

    false:
    a >>= 2;
    bbb = 2;

    a     = 2;
    bbb >>= 2;
    ```

**AlignConsecutiveBitFields** (`AlignConsecutiveStyle`) `clang-format 11` `¶`

: Style of aligning consecutive bit fields.

  `Consecutive` will align the bitfield separators of consecutive lines.
  This will result in formattings like:

  ```c++
  int aaaa : 1;
  int b    : 12;
  int ccc  : 8;
  ```

  Nested configuration flags:

  Alignment options.

  They can also be read as a whole for compatibility. The choices are:

  - `None`
  - `Consecutive`
  - `AcrossEmptyLines`
  - `AcrossComments`
  - `AcrossEmptyLinesAndComments`

  For example, to align across empty lines and not across comments, either
  of these work.

  ```c++
  AlignConsecutiveBitFields: AcrossEmptyLines

  AlignConsecutiveBitFields:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: false
  ```

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    #define SHORT_NAME       42
    #define LONGER_NAME      0x007f
    #define EVEN_LONGER_NAME (2)
    #define foo(x)           (x * x)
    #define bar(y, z)        (y + z)

    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int aaaa : 1;
    int b    : 12;
    int ccc  : 8;

    int         aaaa = 12;
    float       b = 23;
    std::string ccc;
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d            = 3;

    false:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d = 3;
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    int d    = 3;
    /* A comment. */
    double e = 4;

    false:
    int d = 3;
    /* A comment. */
    double e = 4;
    ```

  - `bool AlignCompound` Only for `AlignConsecutiveAssignments`.  Whether compound assignments
    like `+=` are aligned along with `=`.

    ```c++
    true:
    a   &= 2;
    bbb  = 2;

    false:
    a &= 2;
    bbb = 2;
    ```

  - `bool AlignFunctionDeclarations` Only for `AlignConsecutiveDeclarations`. Whether function declarations
    are aligned.

    ```c++
    true:
    unsigned int f1(void);
    void         f2(void);
    size_t       f3(void);

    false:
    unsigned int f1(void);
    void f2(void);
    size_t f3(void);
    ```

  - `bool AlignFunctionPointers` Only for `AlignConsecutiveDeclarations`. Whether function pointers are
    aligned.

    ```c++
    true:
    unsigned i;
    int     &r;
    int     *p;
    int      (*f)();

    false:
    unsigned i;
    int     &r;
    int     *p;
    int (*f)();
    ```

  - `bool EnumAssignments` Only for `AlignConsecutiveAssignments`.
    Whether enum assignments are aligned. If `Enabled` is `false`,
    setting this to `true` forces alignment for enum assignments only.
    If `Enabled` is `true`, enum assignments are always aligned.

  - `bool PadOperators` Only for `AlignConsecutiveAssignments`.  Whether short assignment
    operators are left-padded to the same length as long ones in order to
    put all assignment operators to the right of the left hand side.

    ```c++
    true:
    a   >>= 2;
    bbb   = 2;

    a     = 2;
    bbb >>= 2;

    false:
    a >>= 2;
    bbb = 2;

    a     = 2;
    bbb >>= 2;
    ```

**AlignConsecutiveDeclarations** (`AlignConsecutiveStyle`) `clang-format 3.8` `¶`

: Style of aligning consecutive declarations.

  `Consecutive` will align the declaration names of consecutive lines.
  This will result in formattings like:

  ```c++
  int         aaaa = 12;
  float       b = 23;
  std::string ccc;
  ```

  Nested configuration flags:

  Alignment options.

  They can also be read as a whole for compatibility. The choices are:

  - `None`
  - `Consecutive`
  - `AcrossEmptyLines`
  - `AcrossComments`
  - `AcrossEmptyLinesAndComments`

  For example, to align across empty lines and not across comments, either
  of these work.

  ```c++
  AlignConsecutiveDeclarations: AcrossEmptyLines

  AlignConsecutiveDeclarations:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: false
  ```

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    #define SHORT_NAME       42
    #define LONGER_NAME      0x007f
    #define EVEN_LONGER_NAME (2)
    #define foo(x)           (x * x)
    #define bar(y, z)        (y + z)

    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int aaaa : 1;
    int b    : 12;
    int ccc  : 8;

    int         aaaa = 12;
    float       b = 23;
    std::string ccc;
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d            = 3;

    false:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d = 3;
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    int d    = 3;
    /* A comment. */
    double e = 4;

    false:
    int d = 3;
    /* A comment. */
    double e = 4;
    ```

  - `bool AlignCompound` Only for `AlignConsecutiveAssignments`.  Whether compound assignments
    like `+=` are aligned along with `=`.

    ```c++
    true:
    a   &= 2;
    bbb  = 2;

    false:
    a &= 2;
    bbb = 2;
    ```

  - `bool AlignFunctionDeclarations` Only for `AlignConsecutiveDeclarations`. Whether function declarations
    are aligned.

    ```c++
    true:
    unsigned int f1(void);
    void         f2(void);
    size_t       f3(void);

    false:
    unsigned int f1(void);
    void f2(void);
    size_t f3(void);
    ```

  - `bool AlignFunctionPointers` Only for `AlignConsecutiveDeclarations`. Whether function pointers are
    aligned.

    ```c++
    true:
    unsigned i;
    int     &r;
    int     *p;
    int      (*f)();

    false:
    unsigned i;
    int     &r;
    int     *p;
    int (*f)();
    ```

  - `bool EnumAssignments` Only for `AlignConsecutiveAssignments`.
    Whether enum assignments are aligned. If `Enabled` is `false`,
    setting this to `true` forces alignment for enum assignments only.
    If `Enabled` is `true`, enum assignments are always aligned.

  - `bool PadOperators` Only for `AlignConsecutiveAssignments`.  Whether short assignment
    operators are left-padded to the same length as long ones in order to
    put all assignment operators to the right of the left hand side.

    ```c++
    true:
    a   >>= 2;
    bbb   = 2;

    a     = 2;
    bbb >>= 2;

    false:
    a >>= 2;
    bbb = 2;

    a     = 2;
    bbb >>= 2;
    ```

**AlignConsecutiveMacros** (`AlignConsecutiveStyle`) `clang-format 9` `¶`

: Style of aligning consecutive macro definitions.

  `Consecutive` will result in formattings like:

  ```c++
  #define SHORT_NAME       42
  #define LONGER_NAME      0x007f
  #define EVEN_LONGER_NAME (2)
  #define foo(x)           (x * x)
  #define bar(y, z)        (y + z)
  ```

  Nested configuration flags:

  Alignment options.

  They can also be read as a whole for compatibility. The choices are:

  - `None`
  - `Consecutive`
  - `AcrossEmptyLines`
  - `AcrossComments`
  - `AcrossEmptyLinesAndComments`

  For example, to align across empty lines and not across comments, either
  of these work.

  ```c++
  AlignConsecutiveMacros: AcrossEmptyLines

  AlignConsecutiveMacros:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: false
  ```

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    #define SHORT_NAME       42
    #define LONGER_NAME      0x007f
    #define EVEN_LONGER_NAME (2)
    #define foo(x)           (x * x)
    #define bar(y, z)        (y + z)

    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int aaaa : 1;
    int b    : 12;
    int ccc  : 8;

    int         aaaa = 12;
    float       b = 23;
    std::string ccc;
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d            = 3;

    false:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d = 3;
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    int d    = 3;
    /* A comment. */
    double e = 4;

    false:
    int d = 3;
    /* A comment. */
    double e = 4;
    ```

  - `bool AlignCompound` Only for `AlignConsecutiveAssignments`.  Whether compound assignments
    like `+=` are aligned along with `=`.

    ```c++
    true:
    a   &= 2;
    bbb  = 2;

    false:
    a &= 2;
    bbb = 2;
    ```

  - `bool AlignFunctionDeclarations` Only for `AlignConsecutiveDeclarations`. Whether function declarations
    are aligned.

    ```c++
    true:
    unsigned int f1(void);
    void         f2(void);
    size_t       f3(void);

    false:
    unsigned int f1(void);
    void f2(void);
    size_t f3(void);
    ```

  - `bool AlignFunctionPointers` Only for `AlignConsecutiveDeclarations`. Whether function pointers are
    aligned.

    ```c++
    true:
    unsigned i;
    int     &r;
    int     *p;
    int      (*f)();

    false:
    unsigned i;
    int     &r;
    int     *p;
    int (*f)();
    ```

  - `bool EnumAssignments` Only for `AlignConsecutiveAssignments`.
    Whether enum assignments are aligned. If `Enabled` is `false`,
    setting this to `true` forces alignment for enum assignments only.
    If `Enabled` is `true`, enum assignments are always aligned.

  - `bool PadOperators` Only for `AlignConsecutiveAssignments`.  Whether short assignment
    operators are left-padded to the same length as long ones in order to
    put all assignment operators to the right of the left hand side.

    ```c++
    true:
    a   >>= 2;
    bbb   = 2;

    a     = 2;
    bbb >>= 2;

    false:
    a >>= 2;
    bbb = 2;

    a     = 2;
    bbb >>= 2;
    ```

**AlignConsecutiveShortCaseStatements** (`ShortCaseStatementsAlignmentStyle`) `clang-format 17` `¶`

: Style of aligning consecutive short case labels.
  Only applies if `AllowShortCaseExpressionOnASingleLine` or
  `AllowShortCaseLabelsOnASingleLine` is `true`.

  ```yaml
  # Example of usage:
  AlignConsecutiveShortCaseStatements:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: true
    AlignCaseColons: false
  ```

  Nested configuration flags:

  Alignment options.

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    true:
    switch (level) {
    case log::info:    return "info:";
    case log::warning: return "warning:";
    default:           return "";
    }

    false:
    switch (level) {
    case log::info: return "info:";
    case log::warning: return "warning:";
    default: return "";
    }
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    switch (level) {
    case log::info:    return "info:";
    case log::warning: return "warning:";

    default:           return "";
    }

    false:
    switch (level) {
    case log::info:    return "info:";
    case log::warning: return "warning:";

    default: return "";
    }
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    switch (level) {
    case log::info:    return "info:";
    case log::warning: return "warning:";
    /* A comment. */
    default:           return "";
    }

    false:
    switch (level) {
    case log::info:    return "info:";
    case log::warning: return "warning:";
    /* A comment. */
    default: return "";
    }
    ```

  - `bool AlignCaseArrows` Whether to align the case arrows when aligning short case expressions.

    ```java
    true:
    i = switch (day) {
      case THURSDAY, SATURDAY -> 8;
      case WEDNESDAY          -> 9;
      default                 -> 0;
    };

    false:
    i = switch (day) {
      case THURSDAY, SATURDAY -> 8;
      case WEDNESDAY ->          9;
      default ->                 0;
    };
    ```

  - `bool AlignCaseColons` Whether aligned case labels are aligned on the colon, or on the tokens
    after the colon.

    ```c++
    true:
    switch (level) {
    case log::info   : return "info:";
    case log::warning: return "warning:";
    default          : return "";
    }

    false:
    switch (level) {
    case log::info:    return "info:";
    case log::warning: return "warning:";
    default:           return "";
    }
    ```

**AlignConsecutiveTableGenBreakingDAGArgColons** (`AlignConsecutiveStyle`) `clang-format 19` `¶`

: Style of aligning consecutive TableGen DAGArg operator colons.
  If enabled, align the colon inside DAGArg which have line break inside.
  This works only when TableGenBreakInsideDAGArg is BreakElements or
  BreakAll and the DAGArg is not excepted by
  TableGenBreakingDAGArgOperators's effect.

  ```c++
  let dagarg = (ins
      a  :$src1,
      aa :$src2,
      aaa:$src3
  )
  ```

  Nested configuration flags:

  Alignment options.

  They can also be read as a whole for compatibility. The choices are:

  - `None`
  - `Consecutive`
  - `AcrossEmptyLines`
  - `AcrossComments`
  - `AcrossEmptyLinesAndComments`

  For example, to align across empty lines and not across comments, either
  of these work.

  ```c++
  AlignConsecutiveTableGenBreakingDAGArgColons: AcrossEmptyLines

  AlignConsecutiveTableGenBreakingDAGArgColons:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: false
  ```

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    #define SHORT_NAME       42
    #define LONGER_NAME      0x007f
    #define EVEN_LONGER_NAME (2)
    #define foo(x)           (x * x)
    #define bar(y, z)        (y + z)

    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int aaaa : 1;
    int b    : 12;
    int ccc  : 8;

    int         aaaa = 12;
    float       b = 23;
    std::string ccc;
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d            = 3;

    false:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d = 3;
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    int d    = 3;
    /* A comment. */
    double e = 4;

    false:
    int d = 3;
    /* A comment. */
    double e = 4;
    ```

  - `bool AlignCompound` Only for `AlignConsecutiveAssignments`.  Whether compound assignments
    like `+=` are aligned along with `=`.

    ```c++
    true:
    a   &= 2;
    bbb  = 2;

    false:
    a &= 2;
    bbb = 2;
    ```

  - `bool AlignFunctionDeclarations` Only for `AlignConsecutiveDeclarations`. Whether function declarations
    are aligned.

    ```c++
    true:
    unsigned int f1(void);
    void         f2(void);
    size_t       f3(void);

    false:
    unsigned int f1(void);
    void f2(void);
    size_t f3(void);
    ```

  - `bool AlignFunctionPointers` Only for `AlignConsecutiveDeclarations`. Whether function pointers are
    aligned.

    ```c++
    true:
    unsigned i;
    int     &r;
    int     *p;
    int      (*f)();

    false:
    unsigned i;
    int     &r;
    int     *p;
    int (*f)();
    ```

  - `bool EnumAssignments` Only for `AlignConsecutiveAssignments`.
    Whether enum assignments are aligned. If `Enabled` is `false`,
    setting this to `true` forces alignment for enum assignments only.
    If `Enabled` is `true`, enum assignments are always aligned.

  - `bool PadOperators` Only for `AlignConsecutiveAssignments`.  Whether short assignment
    operators are left-padded to the same length as long ones in order to
    put all assignment operators to the right of the left hand side.

    ```c++
    true:
    a   >>= 2;
    bbb   = 2;

    a     = 2;
    bbb >>= 2;

    false:
    a >>= 2;
    bbb = 2;

    a     = 2;
    bbb >>= 2;
    ```

**AlignConsecutiveTableGenCondOperatorColons** (`AlignConsecutiveStyle`) `clang-format 19` `¶`

: Style of aligning consecutive TableGen cond operator colons.
  Align the colons of cases inside !cond operators.

  ```c++
  !cond(!eq(size, 1) : 1,
        !eq(size, 16): 1,
        true         : 0)
  ```

  Nested configuration flags:

  Alignment options.

  They can also be read as a whole for compatibility. The choices are:

  - `None`
  - `Consecutive`
  - `AcrossEmptyLines`
  - `AcrossComments`
  - `AcrossEmptyLinesAndComments`

  For example, to align across empty lines and not across comments, either
  of these work.

  ```c++
  AlignConsecutiveTableGenCondOperatorColons: AcrossEmptyLines

  AlignConsecutiveTableGenCondOperatorColons:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: false
  ```

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    #define SHORT_NAME       42
    #define LONGER_NAME      0x007f
    #define EVEN_LONGER_NAME (2)
    #define foo(x)           (x * x)
    #define bar(y, z)        (y + z)

    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int aaaa : 1;
    int b    : 12;
    int ccc  : 8;

    int         aaaa = 12;
    float       b = 23;
    std::string ccc;
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d            = 3;

    false:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d = 3;
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    int d    = 3;
    /* A comment. */
    double e = 4;

    false:
    int d = 3;
    /* A comment. */
    double e = 4;
    ```

  - `bool AlignCompound` Only for `AlignConsecutiveAssignments`.  Whether compound assignments
    like `+=` are aligned along with `=`.

    ```c++
    true:
    a   &= 2;
    bbb  = 2;

    false:
    a &= 2;
    bbb = 2;
    ```

  - `bool AlignFunctionDeclarations` Only for `AlignConsecutiveDeclarations`. Whether function declarations
    are aligned.

    ```c++
    true:
    unsigned int f1(void);
    void         f2(void);
    size_t       f3(void);

    false:
    unsigned int f1(void);
    void f2(void);
    size_t f3(void);
    ```

  - `bool AlignFunctionPointers` Only for `AlignConsecutiveDeclarations`. Whether function pointers are
    aligned.

    ```c++
    true:
    unsigned i;
    int     &r;
    int     *p;
    int      (*f)();

    false:
    unsigned i;
    int     &r;
    int     *p;
    int (*f)();
    ```

  - `bool EnumAssignments` Only for `AlignConsecutiveAssignments`.
    Whether enum assignments are aligned. If `Enabled` is `false`,
    setting this to `true` forces alignment for enum assignments only.
    If `Enabled` is `true`, enum assignments are always aligned.

  - `bool PadOperators` Only for `AlignConsecutiveAssignments`.  Whether short assignment
    operators are left-padded to the same length as long ones in order to
    put all assignment operators to the right of the left hand side.

    ```c++
    true:
    a   >>= 2;
    bbb   = 2;

    a     = 2;
    bbb >>= 2;

    false:
    a >>= 2;
    bbb = 2;

    a     = 2;
    bbb >>= 2;
    ```

**AlignConsecutiveTableGenDefinitionColons** (`AlignConsecutiveStyle`) `clang-format 19` `¶`

: Style of aligning consecutive TableGen definition colons.
  This aligns the inheritance colons of consecutive definitions.

  ```c++
  def Def       : Parent {}
  def DefDef    : Parent {}
  def DefDefDef : Parent {}
  ```

  Nested configuration flags:

  Alignment options.

  They can also be read as a whole for compatibility. The choices are:

  - `None`
  - `Consecutive`
  - `AcrossEmptyLines`
  - `AcrossComments`
  - `AcrossEmptyLinesAndComments`

  For example, to align across empty lines and not across comments, either
  of these work.

  ```c++
  AlignConsecutiveTableGenDefinitionColons: AcrossEmptyLines

  AlignConsecutiveTableGenDefinitionColons:
    Enabled: true
    AcrossEmptyLines: true
    AcrossComments: false
  ```

  - `bool Enabled` Whether aligning is enabled.

    ```c++
    #define SHORT_NAME       42
    #define LONGER_NAME      0x007f
    #define EVEN_LONGER_NAME (2)
    #define foo(x)           (x * x)
    #define bar(y, z)        (y + z)

    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int aaaa : 1;
    int b    : 12;
    int ccc  : 8;

    int         aaaa = 12;
    float       b = 23;
    std::string ccc;
    ```

  - `bool AcrossEmptyLines` Whether to align across empty lines.

    ```c++
    true:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d            = 3;

    false:
    int a            = 1;
    int somelongname = 2;
    double c         = 3;

    int d = 3;
    ```

  - `bool AcrossComments` Whether to align across comments.

    ```c++
    true:
    int d    = 3;
    /* A comment. */
    double e = 4;

    false:
    int d = 3;
    /* A comment. */
    double e = 4;
    ```

  - `bool AlignCompound` Only for `AlignConsecutiveAssignments`.  Whether compound assignments
    like `+=` are aligned along with `=`.

    ```c++
    true:
    a   &= 2;
    bbb  = 2;

    false:
    a &= 2;
    bbb = 2;
    ```

  - `bool AlignFunctionDeclarations` Only for `AlignConsecutiveDeclarations`. Whether function declarations
    are aligned.

    ```c++
    true:
    unsigned int f1(void);
    void         f2(void);
    size_t       f3(void);

    false:
    unsigned int f1(void);
    void f2(void);
    size_t f3(void);
    ```

  - `bool AlignFunctionPointers` Only for `AlignConsecutiveDeclarations`. Whether function pointers are
    aligned.

    ```c++
    true:
    unsigned i;
    int     &r;
    int     *p;
    int      (*f)();

    false:
    unsigned i;
    int     &r;
    int     *p;
    int (*f)();
    ```

  - `bool EnumAssignments` Only for `AlignConsecutiveAssignments`.
    Whether enum assignments are aligned. If `Enabled` is `false`,
    setting this to `true` forces alignment for enum assignments only.
    If `Enabled` is `true`, enum assignments are always aligned.

  - `bool PadOperators` Only for `AlignConsecutiveAssignments`.  Whether short assignment
    operators are left-padded to the same length as long ones in order to
    put all assignment operators to the right of the left hand side.

    ```c++
    true:
    a   >>= 2;
    bbb   = 2;

    a     = 2;
    bbb >>= 2;

    false:
    a >>= 2;
    bbb = 2;

    a     = 2;
    bbb >>= 2;
    ```

**AlignEscapedNewlines** (`EscapedNewlineAlignmentStyle`) `clang-format 5` `¶`

: Options for aligning backslashes in escaped newlines.

  Possible values:

  - `ENAS_DontAlign` (in configuration: `DontAlign`)
    Don't align escaped newlines.

    ```c++
    #define A \
      int aaaa; \
      int b; \
      int dddddddddd;
    ```

  - `ENAS_Left` (in configuration: `Left`)
    Align escaped newlines as far left as possible.

    ```c++
    #define A   \
      int aaaa; \
      int b;    \
      int dddddddddd;
    ```

  - `ENAS_LeftWithLastLine` (in configuration: `LeftWithLastLine`)
    Align escaped newlines as far left as possible, using the last line of
    the preprocessor directive as the reference if it's the longest.

    ```c++
    #define A         \
      int aaaa;       \
      int b;          \
      int dddddddddd;
    ```

  - `ENAS_Right` (in configuration: `Right`)
    Align escaped newlines in the right-most column.

    ```c++
    #define A                                                            \
      int aaaa;                                                          \
      int b;                                                             \
      int dddddddddd;
    ```

**AlignOperands** (`OperandAlignmentStyle`) `clang-format 3.5` `¶`

: If `true`, horizontally align operands of binary and ternary
  expressions.

  Possible values:

  - `OAS_DontAlign` (in configuration: `DontAlign`)
    Do not align operands of binary and ternary expressions.
    The wrapped lines are indented `ContinuationIndentWidth` spaces from
    the start of the line.

  - `OAS_Align` (in configuration: `Align`)
    Horizontally align operands of binary and ternary expressions.

    Specifically, this aligns operands of a single expression that needs
    to be split over multiple lines, e.g.:

    ```c++
    int aaa = bbbbbbbbbbbbbbb +
              ccccccccccccccc;
    ```

    When `BreakBeforeBinaryOperators` is set, the wrapped operator is
    aligned with the operand on the first line.

    ```c++
    int aaa = bbbbbbbbbbbbbbb
              + ccccccccccccccc;
    ```

  - `OAS_AlignAfterOperator` (in configuration: `AlignAfterOperator`)
    Horizontally align operands of binary and ternary expressions.

    This is similar to `OAS_Align`, except when
    `BreakBeforeBinaryOperators` is set, the operator is un-indented so
    that the wrapped operand is aligned with the operand on the first line.

    ```c++
    int aaa = bbbbbbbbbbbbbbb
            + ccccccccccccccc;
    ```

**AlignTrailingComments** (`TrailingCommentsAlignmentStyle`) `clang-format 3.7` `¶`

: Control of trailing comments.

  The alignment stops at closing braces after a line break, and only
  followed by other closing braces, a (`do-`) `while`, a lambda call, or
  a semicolon.

  As of clang-format 16 this option is not a bool but can be set
  to the options. Conventional bool options still can be parsed as before.

  ```yaml
  # Example of usage:
  AlignTrailingComments:
    Kind: Always
    OverEmptyLines: 2
  ```

  Nested configuration flags:

  Alignment options

  - `TrailingCommentsAlignmentKinds Kind`
    Specifies the way to align trailing comments.

    Possible values:

    - `TCAS_Leave` (in configuration: `Leave`)
      Leave trailing comments as they are.

      ```c++
      int a;    // comment
      int ab;       // comment

      int abc;  // comment
      int abcd;     // comment
      ```

    - `TCAS_Always` (in configuration: `Always`)
      Align trailing comments.

      ```c++
      int a;  // comment
      int ab; // comment

      int abc;  // comment
      int abcd; // comment
      ```

    - `TCAS_Never` (in configuration: `Never`)
      Don't align trailing comments but other formatter applies.

      ```c++
      int a; // comment
      int ab; // comment

      int abc; // comment
      int abcd; // comment
      ```

  - `unsigned OverEmptyLines` How many empty lines to apply alignment.
    When both `MaxEmptyLinesToKeep` and `OverEmptyLines` are set to 2,
    it formats like below.

    ```c++
    int a;      // all these

    int ab;     // comments are

    int abcdef; // aligned
    ```

    When `MaxEmptyLinesToKeep` is set to 2 and `OverEmptyLines` is set
    to 1, it formats like below.

    ```c++
    int a;  // these are

    int ab; // aligned

    int abcdef; // but this isn't
    ```

  - `bool AlignPPAndNotPP` If comments following preprocessor directive should be aligned with
    comments that don't.

    ```c++
    true:                               false:
    #define A  // Comment   vs.         #define A  // Comment
    #define AB // Aligned               #define AB // Aligned
    int i;     // Aligned               int i; // Not aligned
    ```

**AllowAllArgumentsOnNextLine** (`Boolean`) `clang-format 9` `¶`

: If a function call or braced initializer list doesn't fit on a line, allow
  putting all arguments onto the next line, even if `BinPackArguments` is
  `false`.

  ```c++
  true:
  callFunction(
      a, b, c, d);

  false:
  callFunction(a,
               b,
               c,
               d);
  ```

**AllowAllConstructorInitializersOnNextLine** (`Boolean`) `clang-format 9` `¶`

: This option is **deprecated**. See `NextLine` of
  `PackConstructorInitializers`.

**AllowAllParametersOfDeclarationOnNextLine** (`Boolean`) `clang-format 3.3` `¶`

: If the function declaration doesn't fit on a line,
  allow putting all parameters of a function declaration onto
  the next line even if `BinPackParameters` is `OnePerLine`.

  ```c++
  true:
  void myFunction(
      int a, int b, int c, int d, int e);

  false:
  void myFunction(int a,
                  int b,
                  int c,
                  int d,
                  int e);
  ```

**AllowBreakBeforeNoexceptSpecifier** (`BreakBeforeNoexceptSpecifierStyle`) `clang-format 18` `¶`

: Controls if there could be a line break before a `noexcept` specifier.

  Possible values:

  - `BBNSS_Never` (in configuration: `Never`)
    No line break allowed.

    ```c++
    void foo(int arg1,
             double arg2) noexcept;

    void bar(int arg1, double arg2) noexcept(
        noexcept(baz(arg1)) &&
        noexcept(baz(arg2)));
    ```

  - `BBNSS_OnlyWithParen` (in configuration: `OnlyWithParen`)
    For a simple `noexcept` there is no line break allowed, but when we
    have a condition it is.

    ```c++
    void foo(int arg1,
             double arg2) noexcept;

    void bar(int arg1, double arg2)
        noexcept(noexcept(baz(arg1)) &&
                 noexcept(baz(arg2)));
    ```

  - `BBNSS_Always` (in configuration: `Always`)
    Line breaks are allowed. But note that because of the associated
    penalties `clang-format` often prefers not to break before the
    `noexcept`.

    ```c++
    void foo(int arg1,
             double arg2) noexcept;

    void bar(int arg1, double arg2)
        noexcept(noexcept(baz(arg1)) &&
                 noexcept(baz(arg2)));
    ```

**AllowBreakBeforeQtProperty** (`Boolean`) `clang-format 22` `¶`

: Allow breaking before `Q_Property` keywords `READ`, `WRITE`, etc. as
  if they were preceded by a comma (`,`). This allows them to be formatted
  according to `BinPackParameters`.

**AllowShortBlocksOnASingleLine** (`ShortBlockStyle`) `clang-format 3.5` `¶`

: Dependent on the value, `while (true) { continue; }` can be put on a
  single line.

  Possible values:

  - `SBS_Never` (in configuration: `Never`)
    Never merge blocks into a single line.

    ```c++
    while (true) {
    }
    while (true) {
      continue;
    }
    ```

  - `SBS_Empty` (in configuration: `Empty`)
    Only merge empty blocks.

    ```c++
    while (true) {}
    while (true) {
      continue;
    }
    ```

  - `SBS_Always` (in configuration: `Always`)
    Always merge short blocks into a single line.

    ```c++
    while (true) {}
    while (true) { continue; }
    ```

**AllowShortCaseExpressionOnASingleLine** (`Boolean`) `clang-format 19` `¶`

: Whether to merge a short switch labeled rule into a single line.

  ```java
  true:                               false:
  switch (a) {           vs.          switch (a) {
  case 1 -> 1;                        case 1 ->
  default -> 0;                         1;
  };                                  default ->
                                        0;
                                      };
  ```

**AllowShortCaseLabelsOnASingleLine** (`Boolean`) `clang-format 3.6` `¶`

: If `true`, short case labels will be contracted to a single line.

  ```c++
  true:                                   false:
  switch (a) {                    vs.     switch (a) {
  case 1: x = 1; break;                   case 1:
  case 2: return;                           x = 1;
  }                                         break;
                                          case 2:
                                            return;
                                          }
  ```

**AllowShortCompoundRequirementOnASingleLine** (`Boolean`) `clang-format 18` `¶`

: Allow short compound requirement on a single line.

  ```c++
  true:
  template <typename T>
  concept c = requires(T x) {
    { x + 1 } -> std::same_as<int>;
  };

  false:
  template <typename T>
  concept c = requires(T x) {
    {
      x + 1
    } -> std::same_as<int>;
  };
  ```

**AllowShortEnumsOnASingleLine** (`Boolean`) `clang-format 11` `¶`

: Allow short enums on a single line.

  ```c++
  true:
  enum { A, B } myEnum;

  false:
  enum {
    A,
    B
  } myEnum;
  ```

**AllowShortFunctionsOnASingleLine** (`ShortFunctionStyle`) `clang-format 3.5` `¶`

: Dependent on the value, `int f() { return 0; }` can be put on a
  single line.

  Nested configuration flags:

  Different styles for merging short functions containing at most one
  statement.

  They can be read as a whole for compatibility. The choices are:

  - `None`
    Never merge functions into a single line.

  - `InlineOnly`
    Only merge functions defined inside a class. Same as `inline`,
    except it does not imply `empty`: i.e. top level empty functions
    are not merged either. See `Inline` of `ShortFunctionStyle`.

    ```c++
    class Foo {
      void f() { foo(); }
    };
    void f() {
      foo();
    }
    void f() {
    }
    ```

  - `Empty`
    Only merge empty functions. See `Empty` of `ShortFunctionStyle`.

    ```c++
    void f() {}
    void f2() {
      bar2();
    }
    ```

  - `Inline`
    Only merge functions defined inside a class. Implies `empty`. See
    `Inline` and `Empty` of `ShortFunctionStyle`.

    ```c++
    class Foo {
      void f() { foo(); }
    };
    void f() {
      foo();
    }
    void f() {}
    ```

  - `All`
    Merge all functions fitting on a single line.

    ```c++
    class Foo {
      void f() { foo(); }
    };
    void f() { bar(); }
    ```

  Also can be specified as a nested configuration flag:

  ```yaml
  # Example of usage:
  AllowShortFunctionsOnASingleLine: InlineOnly

  # or more granular control:
  AllowShortFunctionsOnASingleLine:
    Empty: false
    Inline: true
    Other: false
  ```

  - `bool Empty` Merge top-level empty functions.

    ```c++
    void f() {}
    void f2() {
      bar2();
    }
    void f3() { /* comment */ }
    ```

  - `bool Inline` Merge functions defined inside a class.

    ```c++
    class Foo {
      void f() { foo(); }
      void g() {}
    };
    void f() {
      foo();
    }
    void f() {
    }
    ```

  - `bool Other` Merge all functions fitting on a single line. Please note that this
    control does not include Empty

    ```c++
    class Foo {
      void f() { foo(); }
    };
    void f() { bar(); }
    ```

**AllowShortIfStatementsOnASingleLine** (`ShortIfStyle`) `clang-format 3.3` `¶`

: Dependent on the value, `if (a) return;` can be put on a single line.

  Possible values:

  - `SIS_Never` (in configuration: `Never`)
    Never put short ifs on the same line.

    ```c++
    if (a)
      return;

    if (b)
      return;
    else
      return;

    if (c)
      return;
    else {
      return;
    }
    ```

  - `SIS_WithoutElse` (in configuration: `WithoutElse`)
    Put short ifs on the same line only if there is no else statement.

    ```c++
    if (a) return;

    if (b)
      return;
    else
      return;

    if (c)
      return;
    else {
      return;
    }
    ```

  - `SIS_OnlyFirstIf` (in configuration: `OnlyFirstIf`)
    Put short ifs, but not else ifs nor else statements, on the same line.

    ```c++
    if (a) return;

    if (b) return;
    else if (b)
      return;
    else
      return;

    if (c) return;
    else {
      return;
    }
    ```

  - `SIS_AllIfsAndElse` (in configuration: `AllIfsAndElse`)
    Always put short ifs, else ifs and else statements on the same
    line.

    ```c++
    if (a) return;

    if (b) return;
    else return;

    if (c) return;
    else {
      return;
    }
    ```

**AllowShortLambdasOnASingleLine** (`ShortLambdaStyle`) `clang-format 9` `¶`

: Dependent on the value, `auto lambda []() { return 0; }` can be put on a
  single line.

  Possible values:

  - `SLS_None` (in configuration: `None`)
    Never merge lambdas into a single line.

  - `SLS_Empty` (in configuration: `Empty`)
    Only merge empty lambdas.

    ```c++
    auto lambda = [](int a) {};
    auto lambda2 = [](int a) {
        return a;
    };
    ```

  - `SLS_Inline` (in configuration: `Inline`)
    Merge lambda into a single line if the lambda is argument of a function.

    ```c++
    auto lambda = [](int x, int y) {
        return x < y;
    };
    sort(a.begin(), a.end(), [](int x, int y) { return x < y; });
    ```

  - `SLS_All` (in configuration: `All`)
    Merge all lambdas fitting on a single line.

    ```c++
    auto lambda = [](int a) {};
    auto lambda2 = [](int a) { return a; };
    ```

**AllowShortLoopsOnASingleLine** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, `while (true) continue;` can be put on a single
  line.

**AllowShortNamespacesOnASingleLine** (`Boolean`) `clang-format 20` `¶`

: If `true`, `namespace a { class b; }` can be put on a single line.

**AllowShortRecordOnASingleLine** (`ShortRecordStyle`) `clang-format 23` `¶`

: Dependent on the value, `struct bar { int i; };` can be put on a single
  line.

  Possible values:

  - `SRS_Never` (in configuration: `Never`)
    Never merge records into a single line.

  - `SRS_EmptyAndAttached` (in configuration: `EmptyAndAttached`)
    Only merge empty records if the opening brace was not wrapped,
    i.e. the corresponding `BraceWrapping.After...` option was not set.

  - `SRS_Empty` (in configuration: `Empty`)
    Only merge empty records.

    ```c++
    struct foo {};
    struct bar
    {
      int i;
    };
    ```

  - `SRS_Always` (in configuration: `Always`)
    Merge all records that fit on a single line.

    ```c++
    struct foo {};
    struct bar { int i; };
    ```

**AlwaysBreakAfterDefinitionReturnType** (`DefinitionReturnTypeBreakingStyle`) `clang-format 3.7` `¶`

: The function definition return type breaking style to use.  This
  option is **deprecated** and is retained for backwards compatibility.

  Possible values:

  - `DRTBS_None` (in configuration: `None`)
    Break after return type automatically.
    `PenaltyReturnTypeOnItsOwnLine` is taken into account.

  - `DRTBS_All` (in configuration: `All`)
    Always break after the return type.

  - `DRTBS_TopLevel` (in configuration: `TopLevel`)
    Always break after the return types of top-level functions.

**AlwaysBreakAfterReturnType** (`deprecated`) `clang-format 3.8` `¶`

: This option is renamed to `BreakAfterReturnType`.

**AlwaysBreakBeforeMultilineStrings** (`Boolean`) `clang-format 3.4` `¶`

: If `true`, always break before multiline string literals.

  This flag is mean to make cases where there are multiple multiline strings
  in a file look more consistent. Thus, it will only take effect if wrapping
  the string at that point leads to it being indented
  `ContinuationIndentWidth` spaces from the start of the line.

  ```c++
  true:                                  false:
  aaaa =                         vs.     aaaa = "bbbb"
      "bbbb"                                    "cccc";
      "cccc";
  ```

**AlwaysBreakTemplateDeclarations** (`deprecated`) `clang-format 3.4` `¶`

: This option is renamed to `BreakTemplateDeclarations`.

**AttributeMacros** (`List of Strings`) `clang-format 12` `¶`

: A vector of strings that should be interpreted as attributes/qualifiers
  instead of identifiers. This can be useful for language extensions or
  static analyzer annotations.

  For example:

  ```c++
  x = (char *__capability)&y;
  int function(void) __unused;
  void only_writes_to_buffer(char *__output buffer);
  ```

  In the .clang-format configuration file, this can be configured like:

  ```yaml
  AttributeMacros: [__capability, __output, __unused]
  ```

**BinPackArguments** (`Boolean`) `clang-format 3.7` `¶`

: This option is **deprecated**. See `BinPack` of `PackArguments`.

**BinPackLongBracedList** (`Boolean`) `clang-format 21` `¶`

: If `BinPackLongBracedList` is `true` it overrides
  `BinPackArguments` if there are 20 or more items in a braced
  initializer list.

  ```c++
  BinPackLongBracedList: false  vs.    BinPackLongBracedList: true
  vector<int> x{                       vector<int> x{1, 2, ...,
                                                     20, 21};
              1,
              2,
              ...,
              20,
              21};
  ```

**BinPackParameters** (`BinPackParametersStyle`) `clang-format 3.7` `¶`

: This option is **deprecated**. See `BinPack` of `PackParameters`.

  Possible values:

  - `BPPS_BinPack` (in configuration: `BinPack`)
    Bin-pack parameters.

    ```c++
    void f(int a, int bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
           int ccccccccccccccccccccccccccccccccccccccccccc);
    ```

  - `BPPS_OnePerLine` (in configuration: `OnePerLine`)
    Put all parameters on the current line if they fit.
    Otherwise, put each one on its own line.

    ```c++
    void f(int a, int b, int c);

    void f(int a,
           int b,
           int ccccccccccccccccccccccccccccccccccccc);
    ```

  - `BPPS_AlwaysOnePerLine` (in configuration: `AlwaysOnePerLine`)
    Always put each parameter on its own line.

    ```c++
    void f(int a,
           int b,
           int c);
    ```

  - `BPPS_UseBreakAfter` (in configuration: `UseBreakAfter`)
    Use the `BreakAfter` option to handle parameter packing instead.
    If the `BreakAfter` limit is not exceeded, behave like `BinPack`.

**BitFieldColonSpacing** (`BitFieldColonSpacingStyle`) `clang-format 12` `¶`

: The BitFieldColonSpacingStyle to use for bitfields.

  Possible values:

  - `BFCS_Both` (in configuration: `Both`)
    Add one space on each side of the `:`

    ```c++
    unsigned bf : 2;
    ```

  - `BFCS_None` (in configuration: `None`)
    Add no space around the `:` (except when needed for
    `AlignConsecutiveBitFields`).

    ```c++
    unsigned bf:2;
    ```

  - `BFCS_Before` (in configuration: `Before`)
    Add space before the `:` only

    ```c++
    unsigned bf :2;
    ```

  - `BFCS_After` (in configuration: `After`)
    Add space after the `:` only (space may be added before if
    needed for `AlignConsecutiveBitFields`).

    ```c++
    unsigned bf: 2;
    ```

**BraceWrapping** (`BraceWrappingFlags`) `clang-format 3.8` `¶`

: Control of individual brace wrapping cases.

  If `BreakBeforeBraces` is set to `Custom`, use this to specify how
  each individual brace case should be handled. Otherwise, this is ignored.

  ```yaml
  # Example of usage:
  BreakBeforeBraces: Custom
  BraceWrapping:
    AfterEnum: true
    AfterStruct: false
    SplitEmptyFunction: false
  ```

  Nested configuration flags:

  Precise control over the wrapping of braces.

  ```yaml
  # Should be declared this way:
  BreakBeforeBraces: Custom
  BraceWrapping:
      AfterClass: true
  ```

  - `bool AfterCaseLabel` Wrap case labels.

    ```c++
    false:                                true:
    switch (foo) {                vs.     switch (foo) {
      case 1: {                             case 1:
        bar();                              {
        break;                                bar();
      }                                       break;
      default: {                            }
        plop();                             default:
      }                                     {
    }                                         plop();
                                            }
                                          }
    ```

  - `bool AfterClass` Wrap class definitions.

    ```c++
    true:
    class foo
    {};

    false:
    class foo {};
    ```

  - `BraceWrappingAfterControlStatementStyle AfterControlStatement`
    Wrap control statements (`if`/`for`/`while`/`switch`/..).

    Possible values:

    - `BWACS_Never` (in configuration: `Never`)
      Never wrap braces after a control statement.

      ```c++
      if (foo()) {
      } else {
      }
      for (int i = 0; i < 10; ++i) {
      }
      ```

    - `BWACS_MultiLine` (in configuration: `MultiLine`)
      Only wrap braces after a multi-line control statement.

      ```c++
      if (foo && bar &&
          baz)
      {
        quux();
      }
      while (foo || bar) {
      }
      ```

    - `BWACS_Always` (in configuration: `Always`)
      Always wrap braces after a control statement.

      ```c++
      if (foo())
      {
      } else
      {}
      for (int i = 0; i < 10; ++i)
      {}
      ```

  - `bool AfterEnum` Wrap enum definitions.

    ```c++
    true:
    enum X : int
    {
      B
    };

    false:
    enum X : int { B };
    ```

  - `bool AfterFunction` Wrap function definitions.

    ```c++
    true:
    void foo()
    {
      bar();
      bar2();
    }

    false:
    void foo() {
      bar();
      bar2();
    }
    ```

  - `bool AfterNamespace` Wrap namespace definitions.

    ```c++
    true:
    namespace
    {
    int foo();
    int bar();
    }

    false:
    namespace {
    int foo();
    int bar();
    }
    ```

  - `bool AfterObjCDeclaration` Wrap ObjC definitions (interfaces, implementations...).

    @autoreleasepool and @synchronized blocks are wrapped
    according to `AfterControlStatement` flag.

  - `bool AfterRequiresExpression` Wrap requires expression body.

    ```c++
    true:
    template <typename T>
    concept C = requires(T t)
    {
      foo(t);
    };

    false:
    template <typename T>
    concept C = requires(T t) {
      foo(t);
    };
    ```

  - `bool AfterStruct` Wrap struct definitions.

    ```c++
    true:
    struct foo
    {
      int x;
    };

    false:
    struct foo {
      int x;
    };
    ```

  - `bool AfterUnion` Wrap union definitions.

    ```c++
    true:
    union foo
    {
      int x;
    }

    false:
    union foo {
      int x;
    }
    ```

  - `bool AfterExportBlock` Wrap export blocks.

    ```c++
    true:                            false:
    export             vs.           export {
    {                                  int foo();
      int foo();                     }
    }
    ```

  - `bool AfterExternBlock` Wrap extern blocks.

    ```c++
    true:
    extern "C"
    {
      int foo();
    }

    false:
    extern "C" {
    int foo();
    }
    ```

  - `bool BeforeCatch` Wrap before `catch`.

    ```c++
    true:
    try {
      foo();
    }
    catch () {
    }

    false:
    try {
      foo();
    } catch () {
    }
    ```

  - `bool BeforeElse` Wrap before `else`.

    ```c++
    true:
    if (foo()) {
    }
    else {
    }

    false:
    if (foo()) {
    } else {
    }
    ```

  - `bool BeforeLambdaBody` Wrap lambda block.

    ```c++
    true:
    connect(
      []()
      {
        foo();
        bar();
      });

    false:
    connect([]() {
      foo();
      bar();
    });
    ```

  - `bool BeforeWhile` Wrap before `while`.

    ```c++
    true:
    do {
      foo();
    }
    while (1);

    false:
    do {
      foo();
    } while (1);
    ```

  - `bool IndentBraces` Indent the wrapped braces themselves.

  - `bool SplitEmptyFunction` If `false`, empty function body can be put on a single line.
    This option is used only if the opening brace of the function has
    already been wrapped, i.e. the `AfterFunction` brace wrapping mode is
    set, and the function could/should not be put on a single line (as per
    `AllowShortFunctionsOnASingleLine` and constructor formatting
    options).

    ```c++
    false:          true:
    int f()   vs.   int f()
    {}              {
                    }
    ```

  - `bool SplitEmptyRecord` If `false`, empty record (e.g. class, struct or union) body
    can be put on a single line. This option is used only if the opening
    brace of the record has already been wrapped, i.e. the `AfterClass`
    (for classes) brace wrapping mode is set.

    ```c++
    false:           true:
    class Foo   vs.  class Foo
    {}               {
                     }
    ```

  - `bool SplitEmptyNamespace` If `false`, empty namespace body can be put on a single line.
    This option is used only if the opening brace of the namespace has
    already been wrapped, i.e. the `AfterNamespace` brace wrapping mode is
    set.

    ```c++
    false:               true:
    namespace Foo   vs.  namespace Foo
    {}                   {
                         }
    ```

**BracedInitializerIndentWidth** (`Integer`) `clang-format 17` `¶`

: The number of columns to use to indent the contents of braced init lists.
  If unset or negative, `ContinuationIndentWidth` is used.

  ```c++
  AlignAfterOpenBracket: AlwaysBreak
  BracedInitializerIndentWidth: 2

  void f() {
    SomeClass c{
      "foo",
      "bar",
      "baz",
    };
    auto s = SomeStruct{
      .foo = "foo",
      .bar = "bar",
      .baz = "baz",
    };
    SomeArrayT a[3] = {
      {
        foo,
        bar,
      },
      {
        foo,
        bar,
      },
      SomeArrayT{},
    };
  }
  ```

**BreakAdjacentStringLiterals** (`Boolean`) `clang-format 18` `¶`

: Break between adjacent string literals.

  ```c++
  true:
  return "Code"
         "\0\52\26\55\55\0"
         "x013"
         "\02\xBA";
  false:
  return "Code" "\0\52\26\55\55\0" "x013" "\02\xBA";
  ```

**BreakAfterAttributes** (`AttributeBreakingStyle`) `clang-format 16` `¶`

: Break after a group of C++11 attributes before variable or function
  (including constructor/destructor) declaration/definition names or before
  control statements, i.e. `if`, `switch` (including `case` and
  `default` labels), `for`, and `while` statements.

  Possible values:

  - `ABS_Always` (in configuration: `Always`)
    Always break after the last attribute of the group.

    ```c++
    [[maybe_unused]]
    const int i;
    [[gnu::const]] [[maybe_unused]]
    int j;

    [[nodiscard]]
    inline int f();
    [[gnu::const]] [[nodiscard]]
    int g();

    [[likely]]
    if (a)
      f();
    else
      g();

    switch (b) {
    [[unlikely]]
    case 1:
      ++b;
      break;
    [[likely]]
    default:
      return;
    }
    ```

  - `ABS_Leave` (in configuration: `Leave`)
    Leave the line breaking after the last attribute of the group as is.

    ```c++
    [[maybe_unused]] const int i;
    [[gnu::const]] [[maybe_unused]]
    int j;

    [[nodiscard]] inline int f();
    [[gnu::const]] [[nodiscard]]
    int g();

    [[likely]] if (a)
      f();
    else
      g();

    switch (b) {
    [[unlikely]] case 1:
      ++b;
      break;
    [[likely]]
    default:
      return;
    }
    ```

  - `ABS_LeaveAll` (in configuration: `LeaveAll`)
    Same as `Leave` except that it applies to all attributes of the group.

    ```c++
    [[deprecated("Don't use this version")]]
    [[nodiscard]]
    bool foo() {
      return true;
    }

    [[deprecated("Don't use this version")]]
    [[nodiscard]] bool bar() {
      return true;
    }
    ```

  - `ABS_Never` (in configuration: `Never`)
    Never break after the last attribute of the group.

    ```c++
    [[maybe_unused]] const int i;
    [[gnu::const]] [[maybe_unused]] int j;

    [[nodiscard]] inline int f();
    [[gnu::const]] [[nodiscard]] int g();

    [[likely]] if (a)
      f();
    else
      g();

    switch (b) {
    [[unlikely]] case 1:
      ++b;
      break;
    [[likely]] default:
      return;
    }
    ```

**BreakAfterJavaFieldAnnotations** (`Boolean`) `clang-format 3.8` `¶`

: Break after each annotation on a field in Java files.

  ```java
  true:                                  false:
  @Partial                       vs.     @Partial @Mock DataLoad loader;
  @Mock
  DataLoad loader;
  ```

**BreakAfterOpenBracketBracedList** (`Boolean`) `clang-format 22` `¶`

: Force break after the left bracket of a braced initializer list (when
  `Cpp11BracedListStyle` is `true`) when the list exceeds the column
  limit.

  ```c++
  true:                             false:
  vector<int> x {         vs.       vector<int> x {1,
     1, 2, 3}                            2, 3}
  ```

**BreakAfterOpenBracketFunction** (`Boolean`) `clang-format 22` `¶`

: Force break after the left parenthesis of a function (declaration,
  definition, call) when the parameters exceed the column limit.

  ```c++
  true:                             false:
  foo (                   vs.       foo (a,
     a , b)                              b)
  ```

**BreakAfterOpenBracketIf** (`Boolean`) `clang-format 22` `¶`

: Force break after the left parenthesis of an if control statement
  when the expression exceeds the column limit.

  ```c++
  true:                             false:
  if constexpr (          vs.       if constexpr (a ||
     a || b)                                      b)
  ```

**BreakAfterOpenBracketLoop** (`Boolean`) `clang-format 22` `¶`

: Force break after the left parenthesis of a loop control statement
  when the expression exceeds the column limit.

  ```c++
  true:                             false:
  while (                  vs.      while (a &&
     a && b) {                             b) {
  ```

**BreakAfterOpenBracketSwitch** (`Boolean`) `clang-format 22` `¶`

: Force break after the left parenthesis of a switch control statement
  when the expression exceeds the column limit.

  ```c++
  true:                             false:
  switch (                 vs.      switch (a +
     a + b) {                               b) {
  ```

**BreakAfterReturnType** (`ReturnTypeBreakingStyle`) `clang-format 19` `¶`

: The function declaration return type breaking style to use.

  Possible values:

  - `RTBS_None` (in configuration: `None`)
    This is **deprecated**. See `Automatic` below.

  - `RTBS_Automatic` (in configuration: `Automatic`)
    Break after return type based on `PenaltyReturnTypeOnItsOwnLine`.

    ```c++
    class A {
      int f() { return 0; };
    };
    int f();
    int f() { return 1; }
    int
    LongName::AnotherLongName();
    ```

  - `RTBS_ExceptShortType` (in configuration: `ExceptShortType`)
    Same as `Automatic` above, except that there is no break after short
    return types.

    ```c++
    class A {
      int f() { return 0; };
    };
    int f();
    int f() { return 1; }
    int LongName::
        AnotherLongName();
    ```

  - `RTBS_All` (in configuration: `All`)
    Always break after the return type.

    ```c++
    class A {
      int
      f() {
        return 0;
      };
    };
    int
    f();
    int
    f() {
      return 1;
    }
    int
    LongName::AnotherLongName();
    ```

  - `RTBS_TopLevel` (in configuration: `TopLevel`)
    Always break after the return types of top-level functions.

    ```c++
    class A {
      int f() { return 0; };
    };
    int
    f();
    int
    f() {
      return 1;
    }
    int
    LongName::AnotherLongName();
    ```

  - `RTBS_AllDefinitions` (in configuration: `AllDefinitions`)
    Always break after the return type of function definitions.

    ```c++
    class A {
      int
      f() {
        return 0;
      };
    };
    int f();
    int
    f() {
      return 1;
    }
    int
    LongName::AnotherLongName();
    ```

  - `RTBS_TopLevelDefinitions` (in configuration: `TopLevelDefinitions`)
    Always break after the return type of top-level definitions.

    ```c++
    class A {
      int f() { return 0; };
    };
    int f();
    int
    f() {
      return 1;
    }
    int
    LongName::AnotherLongName();
    ```

**BreakArrays** (`Boolean`) `clang-format 16` `¶`

: If `true`, clang-format will always break after a Json array `[`
  otherwise it will scan until the closing `]` to determine if it should
  add newlines between elements (prettier compatible).

  This is currently only for formatting JSON.

  ```c++
  true:                                  false:
  [                          vs.      [1, 2, 3, 4]
    1,
    2,
    3,
    4
  ]
  ```

**BreakBeforeBinaryOperators** (`BinaryOperatorStyle`) `clang-format 3.6` `¶`

: The way to wrap binary operators.

  Possible values:

  - `BOS_None` (in configuration: `None`)
    Break after operators.

    ```c++
    LooooooooooongType loooooooooooooooooooooongVariable =
        someLooooooooooooooooongFunction();

    bool value = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa +
                         aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ==
                     aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa &&
                 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa >
                     ccccccccccccccccccccccccccccccccccccccccc;
    ```

  - `BOS_NonAssignment` (in configuration: `NonAssignment`)
    Break before operators that aren't assignments.

    ```c++
    LooooooooooongType loooooooooooooooooooooongVariable =
        someLooooooooooooooooongFunction();

    bool value = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                         + aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                     == aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                 && aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                        > ccccccccccccccccccccccccccccccccccccccccc;
    ```

  - `BOS_All` (in configuration: `All`)
    Break before operators.

    ```c++
    LooooooooooongType loooooooooooooooooooooongVariable
        = someLooooooooooooooooongFunction();

    bool value = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                         + aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                     == aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                 && aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
                        > ccccccccccccccccccccccccccccccccccccccccc;
    ```

**BreakBeforeBraces** (`BraceBreakingStyle`) `clang-format 3.7` `¶`

: The brace breaking style to use.

  Possible values:

  - `BS_Attach` (in configuration: `Attach`)
    Always attach braces to surrounding context.

    ```c++
    namespace N {
    enum E {
      E1,
      E2,
    };

    class C {
    public:
      C();
    };

    bool baz(int i) {
      try {
        do {
          switch (i) {
          case 1: {
            foobar();
            break;
          }
          default: {
            break;
          }
          }
        } while (--i);
        return true;
      } catch (...) {
        handleError();
        return false;
      }
    }

    void foo(bool b) {
      if (b) {
        baz(2);
      } else {
        baz(5);
      }
    }

    void bar() { foo(true); }
    } // namespace N
    ```

  - `BS_Linux` (in configuration: `Linux`)
    Like `Attach`, but break before braces on function, namespace and
    class definitions.

    ```c++
    namespace N
    {
    enum E {
      E1,
      E2,
    };

    class C
    {
    public:
      C();
    };

    bool baz(int i)
    {
      try {
        do {
          switch (i) {
          case 1: {
            foobar();
            break;
          }
          default: {
            break;
          }
          }
        } while (--i);
        return true;
      } catch (...) {
        handleError();
        return false;
      }
    }

    void foo(bool b)
    {
      if (b) {
        baz(2);
      } else {
        baz(5);
      }
    }

    void bar() { foo(true); }
    } // namespace N
    ```

  - `BS_Mozilla` (in configuration: `Mozilla`)
    Like `Attach`, but break before braces on enum, function, and record
    definitions.

    ```c++
    namespace N {
    enum E
    {
      E1,
      E2,
    };

    class C
    {
    public:
      C();
    };

    bool baz(int i)
    {
      try {
        do {
          switch (i) {
          case 1: {
            foobar();
            break;
          }
          default: {
            break;
          }
          }
        } while (--i);
        return true;
      } catch (...) {
        handleError();
        return false;
      }
    }

    void foo(bool b)
    {
      if (b) {
        baz(2);
      } else {
        baz(5);
      }
    }

    void bar() { foo(true); }
    } // namespace N
    ```

  - `BS_Stroustrup` (in configuration: `Stroustrup`)
    Like `Attach`, but break before function definitions, `catch`, and
    `else`.

    ```c++
    namespace N {
    enum E {
      E1,
      E2,
    };

    class C {
    public:
      C();
    };

    bool baz(int i)
    {
      try {
        do {
          switch (i) {
          case 1: {
            foobar();
            break;
          }
          default: {
            break;
          }
          }
        } while (--i);
        return true;
      }
      catch (...) {
        handleError();
        return false;
      }
    }

    void foo(bool b)
    {
      if (b) {
        baz(2);
      }
      else {
        baz(5);
      }
    }

    void bar() { foo(true); }
    } // namespace N
    ```

  - `BS_Allman` (in configuration: `Allman`)
    Always break before braces.

    ```c++
    namespace N
    {
    enum E
    {
      E1,
      E2,
    };

    class C
    {
    public:
      C();
    };

    bool baz(int i)
    {
      try
      {
        do
        {
          switch (i)
          {
          case 1:
          {
            foobar();
            break;
          }
          default:
          {
            break;
          }
          }
        } while (--i);
        return true;
      }
      catch (...)
      {
        handleError();
        return false;
      }
    }

    void foo(bool b)
    {
      if (b)
      {
        baz(2);
      }
      else
      {
        baz(5);
      }
    }

    void bar() { foo(true); }
    } // namespace N
    ```

  - `BS_Whitesmiths` (in configuration: `Whitesmiths`)
    Like `Allman` but always indent braces and line up code with braces.

    ```c++
    namespace N
      {
    enum E
      {
      E1,
      E2,
      };

    class C
      {
    public:
      C();
      };

    bool baz(int i)
      {
      try
        {
        do
          {
          switch (i)
            {
            case 1:
            {
            foobar();
            break;
            }
            default:
            {
            break;
            }
            }
          } while (--i);
        return true;
        }
      catch (...)
        {
        handleError();
        return false;
        }
      }

    void foo(bool b)
      {
      if (b)
        {
        baz(2);
        }
      else
        {
        baz(5);
        }
      }

    void bar() { foo(true); }
      } // namespace N
    ```

  - `BS_GNU` (in configuration: `GNU`)
    Always break before braces and add an extra level of indentation to
    braces of control statements, not to those of class, function
    or other definitions.

    ```c++
    namespace N
    {
    enum E
    {
      E1,
      E2,
    };

    class C
    {
    public:
      C();
    };

    bool baz(int i)
    {
      try
        {
          do
            {
              switch (i)
                {
                case 1:
                  {
                    foobar();
                    break;
                  }
                default:
                  {
                    break;
                  }
                }
            }
          while (--i);
          return true;
        }
      catch (...)
        {
          handleError();
          return false;
        }
    }

    void foo(bool b)
    {
      if (b)
        {
          baz(2);
        }
      else
        {
          baz(5);
        }
    }

    void bar() { foo(true); }
    } // namespace N
    ```

  - `BS_WebKit` (in configuration: `WebKit`)
    Like `Attach`, but break before functions.

    ```c++
    namespace N {
    enum E {
      E1,
      E2,
    };

    class C {
    public:
      C();
    };

    bool baz(int i)
    {
      try {
        do {
          switch (i) {
          case 1: {
            foobar();
            break;
          }
          default: {
            break;
          }
          }
        } while (--i);
        return true;
      } catch (...) {
        handleError();
        return false;
      }
    }

    void foo(bool b)
    {
      if (b) {
        baz(2);
      } else {
        baz(5);
      }
    }

    void bar() { foo(true); }
    } // namespace N
    ```

  - `BS_Custom` (in configuration: `Custom`)
    Configure each individual brace in `BraceWrapping`.

**BreakBeforeCloseBracketBracedList** (`Boolean`) `clang-format 22` `¶`

: Force break before the right bracket of a braced initializer list (when
  `Cpp11BracedListStyle` is `true`) when the list exceeds the column
  limit. The break before the right bracket is only made if there is a
  break after the opening bracket.

  ```c++
  true:                             false:
  vector<int> x {         vs.       vector<int> x {
     1, 2, 3                           1, 2, 3}
  }
  ```

**BreakBeforeCloseBracketFunction** (`Boolean`) `clang-format 22` `¶`

: Force break before the right parenthesis of a function (declaration,
  definition, call) when the parameters exceed the column limit.

  ```c++
  true:                             false:
  foo (                   vs.       foo (
     a , b                             a , b)
  )
  ```

**BreakBeforeCloseBracketIf** (`Boolean`) `clang-format 22` `¶`

: Force break before the right parenthesis of an if control statement
  when the expression exceeds the column limit. The break before the
  closing parenthesis is only made if there is a break after the opening
  parenthesis.

  ```c++
  true:                             false:
  if constexpr (          vs.       if constexpr (
     a || b                            a || b )
  )
  ```

**BreakBeforeCloseBracketLoop** (`Boolean`) `clang-format 22` `¶`

: Force break before the right parenthesis of a loop control statement
  when the expression exceeds the column limit. The break before the
  closing parenthesis is only made if there is a break after the opening
  parenthesis.

  ```c++
  true:                             false:
  while (                  vs.      while (
     a && b                            a && b) {
  ) {
  ```

**BreakBeforeCloseBracketSwitch** (`Boolean`) `clang-format 22` `¶`

: Force break before the right parenthesis of a switch control statement
  when the expression exceeds the column limit. The break before the
  closing parenthesis is only made if there is a break after the opening
  parenthesis.

  ```c++
  true:                             false:
  switch (                 vs.      switch (
     a + b                             a + b) {
  ) {
  ```

**BreakBeforeConceptDeclarations** (`BreakBeforeConceptDeclarationsStyle`) `clang-format 12` `¶`

: The concept declaration style to use.

  Possible values:

  - `BBCDS_Never` (in configuration: `Never`)
    Keep the template declaration line together with `concept`.

    ```c++
    template <typename T> concept C = ...;
    ```

  - `BBCDS_Allowed` (in configuration: `Allowed`)
    Breaking between template declaration and `concept` is allowed. The
    actual behavior depends on the content and line breaking rules and
    penalties.

  - `BBCDS_Always` (in configuration: `Always`)
    Always break before `concept`, putting it in the line after the
    template declaration.

    ```c++
    template <typename T>
    concept C = ...;
    ```

**BreakBeforeInlineASMColon** (`BreakBeforeInlineASMColonStyle`) `clang-format 16` `¶`

: The inline ASM colon style to use.

  Possible values:

  - `BBIAS_Never` (in configuration: `Never`)
    No break before inline ASM colon.

    ```c++
    asm volatile("string", : : val);
    ```

  - `BBIAS_OnlyMultiline` (in configuration: `OnlyMultiline`)
    Break before inline ASM colon if the line length is longer than column
    limit.

    ```c++
    asm volatile("string", : : val);
    asm("cmoveq %1, %2, %[result]"
        : [result] "=r"(result)
        : "r"(test), "r"(new), "[result]"(old));
    ```

  - `BBIAS_Always` (in configuration: `Always`)
    Always break before inline ASM colon.

    ```c++
    asm volatile("string",
                 :
                 : val);
    ```

**BreakBeforeReturnType** (`BreakBeforeReturnTypeStyle`) `clang-format 23` `¶`

: The function declaration/definition return type breaking style to use.
  Trailing return types (`auto f() -> T`) are not affected. To have
  identifier macros (e.g. `__always_inline`) treated as specifiers,
  add them to `AttributeMacros`.

  Possible values:

  - `BBRTS_None` (in configuration: `None`)
    Do not force a break before the return type.

  - `BBRTS_All` (in configuration: `All`)
    Always break before the return type.

    ```c++
    static inline
    void f();
    ```

  - `BBRTS_TopLevel` (in configuration: `TopLevel`)
    Break before the return type of top-level functions only.

  - `BBRTS_AllDefinitions` (in configuration: `AllDefinitions`)
    Break before the return type of function definitions only.

  - `BBRTS_TopLevelDefinitions` (in configuration: `TopLevelDefinitions`)
    Break before the return type of top-level definitions only.

**BreakBeforeTemplateCloser** (`Boolean`) `clang-format 21` `¶`

: If `true`, break before a template closing bracket (`>`) when there is
  a line break after the matching opening bracket (`<`).

  ```c++
  true:
  template <typename Foo, typename Bar>

  template <typename Foo,
            typename Bar>

  template <
      typename Foo,
      typename Bar
  >

  false:
  template <typename Foo, typename Bar>

  template <typename Foo,
            typename Bar>

  template <
      typename Foo,
      typename Bar>
  ```

**BreakBeforeTernaryOperators** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, ternary operators will be placed after line breaks.

  ```c++
  true:
  veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongDescription
      ? firstValue
      : SecondValueVeryVeryVeryVeryLong;

  false:
  veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongDescription ?
      firstValue :
      SecondValueVeryVeryVeryVeryLong;
  ```

**BreakBinaryOperations** (`BreakBinaryOperationsOptions`) `clang-format 20` `¶`

: The break binary operations style to use.

  Nested configuration flags:

  Options for `BreakBinaryOperations`.

  If specified as a simple string (e.g. `OnePerLine`), it behaves like
  the original enum and applies to all binary operators.

  If specified as a struct, allows per-operator configuration:

  ```yaml
  BreakBinaryOperations:
    Default: Never
    PerOperator:
      - Operators: ['&&', '||']
        Style: OnePerLine
        MinChainLength: 3
  ```

  - `BreakBinaryOperationsStyle Default` `clang-format 23`

    The default break style for operators not covered by `PerOperator`.

    Possible values:

    - `BBO_Never` (in configuration: `Never`)
      Don't break binary operations

      ```c++
      aaa + bbbb * ccccc - ddddd +
      eeeeeeeeeeeeeeee;
      ```

    - `BBO_OnePerLine` (in configuration: `OnePerLine`)
      Binary operations will either be all on the same line, or each operation
      will have one line each.

      ```c++
      aaa +
      bbbb *
      ccccc -
      ddddd +
      eeeeeeeeeeeeeeee;
      ```

    - `BBO_RespectPrecedence` (in configuration: `RespectPrecedence`)
      Binary operations of a particular precedence that exceed the column
      limit will have one line each.

      ```c++
      aaa +
      bbbb * ccccc -
      ddddd +
      eeeeeeeeeeeeeeee;
      ```

  - `List of BinaryOperationBreakRules PerOperator` Per-operator override rules.

  - `List of Strings Operators` `clang-format 23` The list of operators this rule applies to, e.g. `&&`, `||`, `|`.
    Alternative spellings (e.g. `and` for `&&`) are accepted.

  - `BreakBinaryOperationsStyle Style`
    The break style for these operators (defaults to `OnePerLine`).

    Possible values:

    - `BBO_Never` (in configuration: `Never`)
      Don't break binary operations

      ```c++
      aaa + bbbb * ccccc - ddddd +
      eeeeeeeeeeeeeeee;
      ```

    - `BBO_OnePerLine` (in configuration: `OnePerLine`)
      Binary operations will either be all on the same line, or each operation
      will have one line each.

      ```c++
      aaa +
      bbbb *
      ccccc -
      ddddd +
      eeeeeeeeeeeeeeee;
      ```

    - `BBO_RespectPrecedence` (in configuration: `RespectPrecedence`)
      Binary operations of a particular precedence that exceed the column
      limit will have one line each.

      ```c++
      aaa +
      bbbb * ccccc -
      ddddd +
      eeeeeeeeeeeeeeee;
      ```

  - `unsigned MinChainLength` Minimum number of operands in a chain before the rule triggers.
    For example, `a && b && c` is a chain of length 3.
    `0` means always break (when the line is too long).

**BreakConstructorInitializers** (`BreakConstructorInitializersStyle`) `clang-format 5` `¶`

: The break constructor initializers style to use.

  Possible values:

  - `BCIS_BeforeColon` (in configuration: `BeforeColon`)
    Break constructor initializers before the colon and after the commas.

    ```c++
    Constructor()
        : initializer1(),
          initializer2()
    ```

  - `BCIS_BeforeComma` (in configuration: `BeforeComma`)
    Break constructor initializers before the colon and commas, and align
    the commas with the colon.

    ```c++
    Constructor()
        : initializer1()
        , initializer2()
    ```

  - `BCIS_AfterColon` (in configuration: `AfterColon`)
    Break constructor initializers after the colon and commas.

    ```c++
    Constructor() :
        initializer1(),
        initializer2()
    ```

  - `BCIS_AfterComma` (in configuration: `AfterComma`)
    Break constructor initializers only after the commas.

    ```c++
    Constructor() : initializer1(),
                    initializer2()
    ```

**BreakFunctionDeclarationParameters** (`Boolean`) `clang-format 23` `¶`

: If `true`, clang-format will always break before function declaration
  parameters.

  ```c++
  true:
  void functionDeclaration(
           int A, int B);

  false:
  void functionDeclaration(int A, int B);

  ```

**BreakFunctionDefinitionParameters** (`Boolean`) `clang-format 19` `¶`

: If `true`, clang-format will always break before function definition
  parameters.

  ```c++
  true:
  void functionDefinition(
           int A, int B) {}

  false:
  void functionDefinition(int A, int B) {}

  ```

**BreakInheritanceList** (`BreakInheritanceListStyle`) `clang-format 7` `¶`

: The inheritance list style to use.

  Possible values:

  - `BILS_BeforeColon` (in configuration: `BeforeColon`)
    Break inheritance list before the colon and after the commas.

    ```c++
    class Foo
        : Base1,
          Base2
    {};
    ```

  - `BILS_BeforeComma` (in configuration: `BeforeComma`)
    Break inheritance list before the colon and commas, and align
    the commas with the colon.

    ```c++
    class Foo
        : Base1
        , Base2
    {};
    ```

  - `BILS_AfterColon` (in configuration: `AfterColon`)
    Break inheritance list after the colon and commas.

    ```c++
    class Foo :
        Base1,
        Base2
    {};
    ```

  - `BILS_AfterComma` (in configuration: `AfterComma`)
    Break inheritance list only after the commas.

    ```c++
    class Foo : Base1,
                Base2
    {};
    ```

**BreakStringLiterals** (`Boolean`) `clang-format 3.9` `¶`

: Allow breaking string literals when formatting.

  In C, C++, and Objective-C:

  ```c++
  true:
  const char* x = "veryVeryVeryVeryVeryVe"
                  "ryVeryVeryVeryVeryVery"
                  "VeryLongString";

  false:
  const char* x =
      "veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongString";
  ```

  In C# and Java:

  ```c++
  true:
  string x = "veryVeryVeryVeryVeryVe" +
             "ryVeryVeryVeryVeryVery" +
             "VeryLongString";

  false:
  string x =
      "veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongString";
  ```

  C# interpolated strings are not broken.

  In Verilog:

  ```c++
  true:
  string x = {"veryVeryVeryVeryVeryVe",
              "ryVeryVeryVeryVeryVery",
              "VeryLongString"};

  false:
  string x =
      "veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongString";
  ```

**BreakTemplateDeclarations** (`BreakTemplateDeclarationsStyle`) `clang-format 19` `¶`

: The template declaration breaking style to use.

  Possible values:

  - `BTDS_Leave` (in configuration: `Leave`)
    Do not change the line breaking before the declaration.

    ```c++
    template <typename T>
    T foo() {
    }
    template <typename T> T foo(int aaaaaaaaaaaaaaaaaaaaa,
                                int bbbbbbbbbbbbbbbbbbbbb) {
    }
    ```

  - `BTDS_No` (in configuration: `No`)
    Do not force break before declaration.
    `PenaltyBreakTemplateDeclaration` is taken into account.

    ```c++
    template <typename T> T foo() {
    }
    template <typename T> T foo(int aaaaaaaaaaaaaaaaaaaaa,
                                int bbbbbbbbbbbbbbbbbbbbb) {
    }
    ```

  - `BTDS_MultiLine` (in configuration: `MultiLine`)
    Force break after template declaration only when the following
    declaration spans multiple lines.

    ```c++
    template <typename T> T foo() {
    }
    template <typename T>
    T foo(int aaaaaaaaaaaaaaaaaaaaa,
          int bbbbbbbbbbbbbbbbbbbbb) {
    }
    ```

  - `BTDS_Yes` (in configuration: `Yes`)
    Always break after template declaration.

    ```c++
    template <typename T>
    T foo() {
    }
    template <typename T>
    T foo(int aaaaaaaaaaaaaaaaaaaaa,
          int bbbbbbbbbbbbbbbbbbbbb) {
    }
    ```

**ColumnLimit** (`Unsigned`) `clang-format 3.7` `¶`

: The column limit.

  A column limit of `0` means that there is no column limit. In this case,
  clang-format will respect the input's line breaking decisions within
  statements unless they contradict other rules.

**CommentPragmas** (`String`) `clang-format 3.7` `¶`

: A regular expression that describes comments with special meaning,
  which should not be split into lines or otherwise changed.

  ```c++
  // CommentPragmas: '^ FOOBAR pragma:'
  // Will leave the following line unaffected
  #include <vector> // FOOBAR pragma: keep
  ```

**CompactCaseLabels** (`Boolean`) `clang-format 24` `¶`

: Keep the break keyword and the following case label on the same line.

  ```c++
  false:                       true:
  switch (n) {      vs.        switch (n) {
    case 1:                      case 1:
      foo();                       foo();
      break;                     break; case 2:
    case 2:                        bar();
      bar();                   }
  }
  ```

**CompactNamespaces** (`Boolean`) `clang-format 5` `¶`

: If `true`, consecutive namespace declarations will be on the same
  line. If `false`, each namespace is declared on a new line.

  ```c++
  true:
  namespace Foo { namespace Bar {
  }}

  false:
  namespace Foo {
  namespace Bar {
  }
  }
  ```

  If it does not fit on a single line, the overflowing namespaces get
  wrapped:

  ```c++
  namespace Foo { namespace Bar {
  namespace Extra {
  }}}
  ```

**ConstructorInitializerAllOnOneLineOrOnePerLine** (`Boolean`) `clang-format 3.7` `¶`

: This option is **deprecated**. See `CurrentLine` of
  `PackConstructorInitializers`.

**ConstructorInitializerIndentWidth** (`Unsigned`) `clang-format 3.7` `¶`

: The number of characters to use for indentation of constructor
  initializer lists as well as inheritance lists.

**ContinuationIndentWidth** (`Unsigned`) `clang-format 3.7` `¶`

: Indent width for line continuations.

  ```c++
  ContinuationIndentWidth: 2

  int i =         //  VeryVeryVeryVeryVeryLongComment
    longFunction( // Again a long comment
      arg);
  ```

**Cpp11BracedListStyle** (`BracedListStyle`) `clang-format 3.4` `¶`

: The style to handle braced lists.

  Possible values:

  - `BLS_Block` (in configuration: `Block`)
    Best suited for pre C++11 braced lists.

    - Spaces inside the braced list.
    - Line break before the closing brace.
    - Indentation with the block indent.

    ```c++
    vector<int> x{ 1, 2, 3, 4 };
    vector<T> x{ {}, {}, {}, {} };
    f(MyMap[{ composite, key }]);
    new int[3]{ 1, 2, 3 };
    Type name{ // Comment
               value
    };
    ```

  - `BLS_FunctionCall` (in configuration: `FunctionCall`)
    Best suited for C++11 braced lists.

    - No spaces inside the braced list.
    - No line break before the closing brace.
    - Indentation with the continuation indent.

    Fundamentally, C++11 braced lists are formatted exactly like function
    calls would be formatted in their place. If the braced list follows a
    name (e.g. a type or variable name), clang-format formats as if the
    `{}` were the parentheses of a function call with that name. If there
    is no name, a zero-length name is assumed.

    ```c++
    vector<int> x{1, 2, 3, 4};
    vector<T> x{{}, {}, {}, {}};
    f(MyMap[{composite, key}]);
    new int[3]{1, 2, 3};
    Type name{ // Comment
        value};
    ```

  - `BLS_AlignFirstComment` (in configuration: `AlignFirstComment`)
    Same as `FunctionCall`, except for the handling of a comment at the
    begin, it then aligns everything following with the comment.

    - No spaces inside the braced list. (Even for a comment at the first
      position.)
    - No line break before the closing brace.
    - Indentation with the continuation indent, except when followed by a
      line comment, then it uses the block indent.

    ```c++
    vector<int> x{1, 2, 3, 4};
    vector<T> x{{}, {}, {}, {}};
    f(MyMap[{composite, key}]);
    new int[3]{1, 2, 3};
    Type name{// Comment
              value};
    ```

**DeriveLineEnding** (`Boolean`) `clang-format 10` `¶`

: This option is **deprecated**. See `DeriveLF` and `DeriveCRLF` of
  `LineEnding`.

**DerivePointerAlignment** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, analyze the formatted file for the most common
  alignment of `&` and `*`.
  Pointer and reference alignment styles are going to be updated according
  to the preferences found in the file.
  `PointerAlignment` is then used only as fallback.

**DisableFormat** (`Boolean`) `clang-format 3.7` `¶`

: Disables formatting completely.

**EmptyLineAfterAccessModifier** (`EmptyLineAfterAccessModifierStyle`) `clang-format 13` `¶`

: Defines when to put an empty line after access modifiers.
  `EmptyLineBeforeAccessModifier` configuration handles the number of
  empty lines between two access modifiers.

  Possible values:

  - `ELAAMS_Never` (in configuration: `Never`)
    Remove all empty lines after access modifiers.

    ```c++
    struct foo {
    private:
      int i;
    protected:
      int j;
      /* comment */
    public:
      foo() {}
    private:
    protected:
    };
    ```

  - `ELAAMS_Leave` (in configuration: `Leave`)
    Keep existing empty lines after access modifiers.
    MaxEmptyLinesToKeep is applied instead.

  - `ELAAMS_Always` (in configuration: `Always`)
    Always add empty line after access modifiers if there are none.
    MaxEmptyLinesToKeep is applied also.

    ```c++
    struct foo {
    private:

      int i;
    protected:

      int j;
      /* comment */
    public:

      foo() {}
    private:

    protected:

    };
    ```

**EmptyLineBeforeAccessModifier** (`EmptyLineBeforeAccessModifierStyle`) `clang-format 12` `¶`

: Defines in which cases to put empty line before access modifiers.

  Possible values:

  - `ELBAMS_Never` (in configuration: `Never`)
    Remove all empty lines before access modifiers.

    ```c++
    struct foo {
    private:
      int i;
    protected:
      int j;
      /* comment */
    public:
      foo() {}
    private:
    protected:
    };
    ```

  - `ELBAMS_Leave` (in configuration: `Leave`)
    Keep existing empty lines before access modifiers.

  - `ELBAMS_LogicalBlock` (in configuration: `LogicalBlock`)
    Add empty line only when access modifier starts a new logical block.
    Logical block is a group of one or more member fields or functions.

    ```c++
    struct foo {
    private:
      int i;

    protected:
      int j;
      /* comment */
    public:
      foo() {}

    private:
    protected:
    };
    ```

  - `ELBAMS_Always` (in configuration: `Always`)
    Always add empty line before access modifiers unless access modifier
    is at the start of struct or class definition.

    ```c++
    struct foo {
    private:
      int i;

    protected:
      int j;
      /* comment */

    public:
      foo() {}

    private:

    protected:
    };
    ```

**EnumTrailingComma** (`EnumTrailingCommaStyle`) `clang-format 21` `¶`

: Insert a comma (if missing) or remove the comma at the end of an `enum`
  enumerator list.

  Setting this option to any value other than `Leave` could lead to
  incorrect code formatting due to clang-format's lack of complete semantic
  information. As such, extra care should be taken to review code changes
  made by this option.

  Possible values:

  - `ETC_Leave` (in configuration: `Leave`)
    Don't insert or remove trailing commas.

    ```c++
    enum { a, b, c, };
    enum Color { red, green, blue };
    ```

  - `ETC_Insert` (in configuration: `Insert`)
    Insert trailing commas.

    ```c++
    enum { a, b, c, };
    enum Color { red, green, blue, };
    ```

  - `ETC_Remove` (in configuration: `Remove`)
    Remove trailing commas.

    ```c++
    enum { a, b, c };
    enum Color { red, green, blue };
    ```

**ExperimentalAutoDetectBinPacking** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, clang-format detects whether function calls and
  definitions are formatted with one parameter per line.

  Each call can be bin-packed, one-per-line or inconclusive. If it is
  inconclusive, e.g. completely on one line, but a decision needs to be
  made, clang-format analyzes whether there are other bin-packed cases in
  the input file and act accordingly.

  This is an experimental flag, that might go away or be renamed. Do
  not use this in config files, etc. Use at your own risk.

**FixNamespaceComments** (`Boolean`) `clang-format 5` `¶`

: If `true`, clang-format adds missing namespace end comments for
  namespaces and fixes invalid existing ones. This doesn't affect short
  namespaces, which are controlled by `ShortNamespaceLines`.

  ```c++
  true:                                  false:
  namespace longNamespace {      vs.     namespace longNamespace {
  void foo();                            void foo();
  void bar();                            void bar();
  } // namespace a                       }
  namespace shortNamespace {             namespace shortNamespace {
  void baz();                            void baz();
  }                                      }
  ```

**ForEachMacros** (`List of Strings`) `clang-format 3.7` `¶`

: A vector of macros that should be interpreted as foreach loops
  instead of as function calls.

  These are expected to be macros of the form:

  ```c++
  FOREACH(<variable-declaration>, ...)
    <loop-body>
  ```

  In the .clang-format configuration file, this can be configured like:

  ```yaml
  ForEachMacros: [RANGES_FOR, FOREACH]
  ```

  For example: BOOST_FOREACH.

**IfMacros** (`List of Strings`) `clang-format 13` `¶`

: A vector of macros that should be interpreted as conditionals
  instead of as function calls.

  These are expected to be macros of the form:

  ```c++
  IF(...)
    <conditional-body>
  else IF(...)
    <conditional-body>
  ```

  In the .clang-format configuration file, this can be configured like:

  ```yaml
  IfMacros: [IF]
  ```

  For example:
  [KJ_IF_MAYBE](https://github.com/capnproto/capnproto/blob/master/kjdoc/tour.md#maybes)

**IncludeBlocks** (`IncludeBlocksStyle`) `clang-format 6` `¶`

: Dependent on the value, multiple `#include` blocks can be sorted
  as one and divided based on category.

  Possible values:

  - `IBS_Preserve` (in configuration: `Preserve`)
    Sort each `#include` block separately.

    ```c++
    #include "b.h"               into      #include "b.h"

    #include <lib/main.h>                  #include "a.h"
    #include "a.h"                         #include <lib/main.h>
    ```

  - `IBS_Merge` (in configuration: `Merge`)
    Merge multiple `#include` blocks together and sort as one.

    ```c++
    #include "b.h"               into      #include "a.h"
                                           #include "b.h"
    #include <lib/main.h>                  #include <lib/main.h>
    #include "a.h"
    ```

  - `IBS_Regroup` (in configuration: `Regroup`)
    Merge multiple `#include` blocks together and sort as one.
    Then split into groups based on category priority. See
    `IncludeCategories`.

    ```c++
    #include "b.h"               into      #include "a.h"
                                           #include "b.h"
    #include <lib/main.h>
    #include "a.h"                         #include <lib/main.h>
    ```

  - `IBS_RegroupByDirectory` (in configuration: `RegroupByDirectory`)
    Merge multiple `#include` blocks together and sort as one.
    It's first grouped by category priority, then by top-level directory
    within each category.

    ```c++
    #include "b/b.h"             into      #include "a/a.h"
    #include "a/b.h"                       #include "a/b.h"
    #include "a/a.h"
                                           #include "b/b.h"
    ```

**IncludeCategories** (`List of IncludeCategories`) `clang-format 3.8` `¶`

: Regular expressions denoting the different `#include` categories
  used for ordering `#includes`.

  [POSIX
  extended](https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap09.html)
  regular expressions are supported.

  These regular expressions are matched against the filename of an include
  (including the <> or "") in order. The value belonging to the first
  matching regular expression is assigned and `#includes` are sorted first
  according to increasing category number and then alphabetically within
  each category.

  If none of the regular expressions match, INT_MAX is assigned as
  category. The main header for a source file automatically gets category 0.
  so that it is generally kept at the beginning of the `#includes`
  (see [LLVM
  style](https://llvm.org/docs/CodingStandards.html#include-style)).
  However, you can also assign negative priorities if you have certain
  headers that always need to be first.

  There is a third and optional field `SortPriority` which can used while
  `IncludeBlocks = IBS_Regroup` to define the priority in which
  `#includes` should be ordered. The value of `Priority` defines the
  order of `#include blocks` and also allows the grouping of `#includes`
  of different priority. `SortPriority` is set to the value of
  `Priority` as default if it is not assigned.

  Each regular expression can be marked as case sensitive with the field
  `CaseSensitive`, per default it is not.

  To configure this in the .clang-format file, use:

  ```yaml
  IncludeCategories:
    - Regex:           '^"(llvm|llvm-c|clang|clang-c)/'
      Priority:        2
      SortPriority:    2
      CaseSensitive:   true
    - Regex:           '^((<|")(gtest|gmock|isl|json)/)'
      Priority:        3
    - Regex:           '<[[:alnum:].]+>'
      Priority:        4
    - Regex:           '.*'
      Priority:        1
      SortPriority:    0
  ```

**IncludeIsMainRegex** (`String`) `clang-format 3.9` `¶`

: Specify a regular expression of suffixes that are allowed in the
  file-to-main-include mapping.

  When guessing whether a #include is the "main" include (to assign
  category 0, see above), use this regex of allowed suffixes to the header
  stem. A partial match is done, so that:
  - `""` means "arbitrary suffix"
  - `"$"` means "no suffix"

  For example, if configured to `"(_test)?$"`, then a header a.h would be
  seen as the "main" include in both a.cc and a_test.cc.

**IncludeIsMainSourceRegex** (`String`) `clang-format 10` `¶`

: Specify a regular expression for files being formatted
  that are allowed to be considered "main" in the
  file-to-main-include mapping.

  By default, clang-format considers files as "main" only when they end
  with: `.c`, `.cc`, `.cpp`, `.c++`, `.cxx`, `.m` or `.mm`
  extensions.
  For these files a guessing of "main" include takes place
  (to assign category 0, see above). This config option allows for
  additional suffixes and extensions for files to be considered as "main".

  For example, if this option is configured to `(Impl\.hpp)$`,
  then a file `ClassImpl.hpp` is considered "main" (in addition to
  `Class.c`, `Class.cc`, `Class.cpp` and so on) and "main
  include file" logic will be executed (with *IncludeIsMainRegex* setting
  also being respected in later phase). Without this option set,
  `ClassImpl.hpp` would not have the main include file put on top
  before any other include.

**IndentAccessModifiers** (`IndentAccessModifierStyle`) `clang-format 13` `¶`

: Specify how access modifiers and record members are indented.

  Possible values:

  - `IAMS_Never` (in configuration: `Never`)
    Use `AccessModifierOffset` for access modifiers and indent members one
    level below the record.

    ```c++
    struct S {
      int before;

    public:
      int after;
    };
    ```

  - `IAMS_Always` (in configuration: `Always`)
    Give access modifiers their own indentation level and indent all
    members two levels below the record. Value of the `AccessModifierOffset`
    is ignored.

    ```c++
    struct S {
        int before;

      public:
        int after;
    };
    ```

  - `IAMS_AfterFirstAccessModifier` (in configuration: `AfterFirstAccessModifier`)
    In C, C++, and Objective-C, indent members one level until the first
    explicit access modifier, then two levels. Other languages use the
    `Always` behavior. Value of the `AccessModifierOffset` is ignored.

    ```c++
    struct S {
      int before;

      public:
        int after;
    };
    ```

**IndentCaseBlocks** (`Boolean`) `clang-format 11` `¶`

: Indent case label blocks one level from the case label.

  When `false`, the block following the case label uses the same
  indentation level as for the case label, treating the case label the same
  as an if-statement.
  When `true`, the block gets indented as a scope block.

  ```c++
  false:                                 true:
  switch (fool) {                vs.     switch (fool) {
  case 1: {                              case 1:
    bar();                                 {
  } break;                                   bar();
  default: {                               }
    plop();                                break;
  }                                      default:
  }                                        {
                                             plop();
                                           }
                                         }
  ```

**IndentCaseLabels** (`Boolean`) `clang-format 3.3` `¶`

: Indent case labels one level from the switch statement.

  When `false`, use the same indentation level as for the switch
  statement. Switch statement body is always indented one level more than
  case labels (except the first block following the case label, which
  itself indents the code - unless IndentCaseBlocks is enabled).

  ```c++
  false:                                 true:
  switch (fool) {                vs.     switch (fool) {
  case 1:                                  case 1:
    bar();                                   bar();
    break;                                   break;
  default:                                 default:
    plop();                                  plop();
  }                                      }
  ```

**IndentExportBlock** (`Boolean`) `clang-format 20` `¶`

: If `true`, clang-format will indent the body of an `export { ... }`
  block. This doesn't affect the formatting of anything else related to
  exported declarations.

  ```c++
  true:                     false:
  export {          vs.     export {
    void foo();             void foo();
    void bar();             void bar();
  }                         }
  ```

**IndentExternBlock** (`IndentExternBlockStyle`) `clang-format 11` `¶`

: IndentExternBlockStyle is the type of indenting of extern blocks.

  Possible values:

  - `IEBS_AfterExternBlock` (in configuration: `AfterExternBlock`)
    Backwards compatible with AfterExternBlock's indenting.

    ```c++
    IndentExternBlock: AfterExternBlock
    BraceWrapping.AfterExternBlock: true
    extern "C"
    {
        void foo();
    }
    ```

    ```c++
    IndentExternBlock: AfterExternBlock
    BraceWrapping.AfterExternBlock: false
    extern "C" {
    void foo();
    }
    ```

  - `IEBS_NoIndent` (in configuration: `NoIndent`)
    Does not indent extern blocks.

    ```c++
    extern "C" {
    void foo();
    }
    ```

  - `IEBS_Indent` (in configuration: `Indent`)
    Indents extern blocks.

    ```c++
    extern "C" {
      void foo();
    }
    ```

**IndentGotoLabels** (`IndentGotoLabelStyle`) `clang-format 10` `¶`

: The goto label indenting style to use.

  Possible values:

  - `IGLS_NoIndent` (in configuration: `NoIndent`)
    Do not indent goto labels.

    ```c++
    int f() {
      if (foo()) {
    label1:
        bar();
      }
    label2:
      return 1;
    }
    ```

  - `IGLS_OuterIndent` (in configuration: `OuterIndent`)
    Indent goto labels to the enclosing block (previous indenting level).

    ```c++
    int f() {
      if (foo()) {
      label1:
        bar();
      }
    label2:
      return 1;
    }
    ```

  - `IGLS_InnerIndent` (in configuration: `InnerIndent`)
    Indent goto labels to the surrounding statements (current indenting
    level).

    ```c++
    int f() {
      if (foo()) {
        label1:
        bar();
      }
      label2:
      return 1;
    }
    ```

  - `IGLS_HalfIndent` (in configuration: `HalfIndent`)
    Indent goto labels to half the indentation of the surrounding code.
    If the indentation width is an odd number, it will round up.

    ```c++
    int f() {
      if (foo()) {
       label1:
        bar();
      }
     label2:
      return 1;
    }
    ```

**IndentPPDirectives** (`PPDirectiveIndentStyle`) `clang-format 6` `¶`

: The preprocessor directive indenting style to use.

  Possible values:

  - `PPDIS_None` (in configuration: `None`)
    Does not indent any directives.

    ```c++
    #if FOO
    #if BAR
    #include <foo>
    #endif
    #endif
    ```

  - `PPDIS_AfterHash` (in configuration: `AfterHash`)
    Indents directives after the hash.

    ```c++
    #if FOO
    #  if BAR
    #    include <foo>
    #  endif
    #endif
    ```

  - `PPDIS_BeforeHash` (in configuration: `BeforeHash`)
    Indents directives before the hash.

    ```c++
    #if FOO
      #if BAR
        #include <foo>
      #endif
    #endif
    ```

  - `PPDIS_Leave` (in configuration: `Leave`)
    Leaves indentation of directives as-is.

    Ignores `PPIndentWidth`.

    ```c++
    #if FOO
      #if BAR
    #include <foo>
      #endif
    #endif
    ```

**IndentRequiresClause** (`Boolean`) `clang-format 15` `¶`

: Indent the requires clause in a template. This only applies when
  `RequiresClausePosition` is `OwnLine`, `OwnLineWithBrace`,
  or `WithFollowing`.

  In clang-format 12, 13 and 14 it was named `IndentRequires`.

  ```c++
  true:
  template <typename It>
    requires Iterator<It>
  void sort(It begin, It end) {
    //....
  }

  false:
  template <typename It>
  requires Iterator<It>
  void sort(It begin, It end) {
    //....
  }
  ```

**IndentWidth** (`Unsigned`) `clang-format 3.7` `¶`

: The number of columns to use for indentation.

  ```c++
  IndentWidth: 3

  void f() {
     someFunction();
     if (true, false) {
        f();
     }
  }
  ```

**IndentWrappedFunctionNames** (`Boolean`) `clang-format 3.7` `¶`

: Indent if a function definition or declaration is wrapped after the
  type.

  ```c++
  true:
  LoooooooooooooooooooooooooooooooooooooooongReturnType
      LoooooooooooooooooooooooooooooooongFunctionDeclaration();

  false:
  LoooooooooooooooooooooooooooooooooooooooongReturnType
  LoooooooooooooooooooooooooooooooongFunctionDeclaration();
  ```

**InsertBraces** (`Boolean`) `clang-format 15` `¶`

: Insert braces after control statements (`if`, `else`, `for`, `do`,
  and `while`) in C++ unless the control statements are inside macro
  definitions or a preprocessor directive separates a control statement
  from its body. Braces may enclose preprocessor directives within a body
  when the same closing-brace position is safe in every branch.

  Setting this option to `true` could lead to incorrect code formatting
  due to clang-format's lack of complete semantic information. As such,
  extra care should be taken to review code changes made by this option.

  ```c++
  false:                                    true:

  if (isa<FunctionDecl>(D))        vs.      if (isa<FunctionDecl>(D)) {
    handleFunctionDecl(D);                    handleFunctionDecl(D);
  else if (isa<VarDecl>(D))                 } else if (isa<VarDecl>(D)) {
    handleVarDecl(D);                         handleVarDecl(D);
  else                                      } else {
    return;                                   return;
                                            }

  while (i--)                      vs.      while (i--) {
    for (auto *A : D.attrs())                 for (auto *A : D.attrs()) {
      handleAttr(A);                            handleAttr(A);
                                              }
                                            }

  do                               vs.      do {
    --i;                                      --i;
  while (i);                                } while (i);
  ```

**InsertNewlineAtEOF** (`Boolean`) `clang-format 16` `¶`

: Insert a newline at end of file if missing.

**InsertTrailingCommas** (`TrailingCommaStyle`) `clang-format 11` `¶`

: If set to `TCS_Wrapped` will insert trailing commas in container
  literals (arrays and objects) that wrap across multiple lines.
  It is currently only available for JavaScript
  and disabled by default `TCS_None`.
  `InsertTrailingCommas` cannot be used together with `BinPackArguments`
  as inserting the comma disables bin-packing.

  ```c++
  TSC_Wrapped:
  const someArray = [
  aaaaaaaaaaaaaaaaaaaaaaaaaa,
  aaaaaaaaaaaaaaaaaaaaaaaaaa,
  aaaaaaaaaaaaaaaaaaaaaaaaaa,
  //                        ^ inserted
  ]
  ```

  Possible values:

  - `TCS_None` (in configuration: `None`)
    Do not insert trailing commas.

  - `TCS_Wrapped` (in configuration: `Wrapped`)
    Insert trailing commas in container literals that were wrapped over
    multiple lines. Note that this is conceptually incompatible with
    bin-packing, because the trailing comma is used as an indicator
    that a container should be formatted one-per-line (i.e. not bin-packed).
    So inserting a trailing comma counteracts bin-packing.

**IntegerLiteralSeparator** (`IntegerLiteralSeparatorStyle`) `clang-format 16` `¶`

: Format integer literal separators (`'` for C/C++ and `_` for C#, Java,
  and JavaScript).

  Nested configuration flags:

  Separator format of integer literals of different bases.

  If negative, remove separators. If  `0`, leave the literal as is. If
  positive, insert separators between digits starting from the rightmost
  digit.

  For example, the config below will leave separators in binary literals
  alone, insert separators in decimal literals to separate the digits into
  groups of 3, and remove separators in hexadecimal literals.

  ```c++
  IntegerLiteralSeparator:
    Binary: 0
    Decimal: 3
    Hex: -1
  ```

  You can also specify a minimum number of digits
  (`BinaryMinDigitsInsert`, `DecimalMinDigitsInsert`, and
  `HexMinDigitsInsert`) the integer literal must have in order for the
  separators to be inserted, and a maximum number of digits
  (`BinaryMaxDigitsRemove`, `DecimalMaxDigitsRemove`, and
  `HexMaxDigitsRemove`) until the separators are removed. This divides the
  literals in 3 regions, always without separator (up until including
  `xxxMaxDigitsRemove`), maybe with, or without separators (up until
  excluding `xxxMinDigitsInsert`), and finally always with separators.

  `BinaryMinDigits`, `DecimalMinDigits`, and `HexMinDigits` are
  deprecated and renamed to `BinaryMinDigitsInsert`,
  `DecimalMinDigitsInsert`, and `HexMinDigitsInsert`, respectively.

  - `int8_t Binary` Format separators in binary literals.

    ```text
    /* -1: */ b = 0b100111101101;
    /*  0: */ b = 0b10011'11'0110'1;
    /*  3: */ b = 0b100'111'101'101;
    /*  4: */ b = 0b1001'1110'1101;
    ```

  - `int8_t BinaryMinDigitsInsert` Format separators in binary literals with a minimum number of digits.

    ```text
    // Binary: 3
    // BinaryMinDigitsInsert: 7
    b1 = 0b101101;
    b2 = 0b1'101'101;
    ```

  - `int8_t BinaryMaxDigitsRemove` Remove separators in binary literals with a maximum number of digits.

    ```text
    // Binary: 3
    // BinaryMinDigitsInsert: 7
    // BinaryMaxDigitsRemove: 4
    b0 = 0b1011; // Always removed.
    b1 = 0b101101; // Not added.
    b2 = 0b1'01'101; // Not removed, not corrected.
    b3 = 0b1'101'101; // Always added.
    b4 = 0b10'1101; // Corrected to 0b101'101.
    ```

  - `int8_t Decimal` Format separators in decimal literals.

    ```text
    /* -1: */ d = 18446744073709550592ull;
    /*  0: */ d = 184467'440737'0'95505'92ull;
    /*  3: */ d = 18'446'744'073'709'550'592ull;
    ```

  - `int8_t DecimalMinDigitsInsert` Format separators in decimal literals with a minimum number of digits.

    ```text
    // Decimal: 3
    // DecimalMinDigitsInsert: 5
    d1 = 2023;
    d2 = 10'000;
    ```

  - `int8_t DecimalMaxDigitsRemove` Remove separators in decimal literals with a maximum number of digits.

    ```text
    // Decimal: 3
    // DecimalMinDigitsInsert: 7
    // DecimalMaxDigitsRemove: 4
    d0 = 2023; // Always removed.
    d1 = 123456; // Not added.
    d2 = 1'23'456; // Not removed, not corrected.
    d3 = 5'000'000; // Always added.
    d4 = 1'23'45; // Corrected to 12'345.
    ```

  - `int8_t Hex` Format separators in hexadecimal literals.

    ```text
    /* -1: */ h = 0xDEADBEEFDEADBEEFuz;
    /*  0: */ h = 0xDEAD'BEEF'DE'AD'BEE'Fuz;
    /*  2: */ h = 0xDE'AD'BE'EF'DE'AD'BE'EFuz;
    ```

  - `int8_t HexMinDigitsInsert` Format separators in hexadecimal literals with a minimum number of
    digits.

    ```text
    // Hex: 2
    // HexMinDigitsInsert: 6
    h1 = 0xABCDE;
    h2 = 0xAB'CD'EF;
    ```

  - `int8_t HexMaxDigitsRemove` Remove separators in hexadecimal literals with a maximum number of
    digits.

    ```text
    // Hex: 2
    // HexMinDigitsInsert: 6
    // HexMaxDigitsRemove: 4
    h0 = 0xAFFE; // Always removed.
    h1 = 0xABCDE; // Not added.
    h2 = 0xABC'DE; // Not removed, not corrected.
    h3 = 0xAB'CD'EF; // Always added.
    h4 = 0xABCD'E; // Corrected to 0xA'BC'DE.
    ```

**JavaImportGroups** (`List of Strings`) `clang-format 8` `¶`

: A vector of prefixes ordered by the desired groups for Java imports.

  One group's prefix can be a subset of another - the longest prefix is
  always matched. Within a group, the imports are ordered lexicographically.
  Static imports are grouped separately and follow the same group rules.
  By default, static imports are placed before non-static imports,
  but this behavior is changed by another option,
  `SortJavaStaticImport`.

  In the .clang-format configuration file, this can be configured like
  in the following yaml example. This will result in imports being
  formatted as in the Java example below.

  ```yaml
  JavaImportGroups: [com.example, com, org]
  ```

  ```java
  import static com.example.function1;

  import static com.test.function2;

  import static org.example.function3;

  import com.example.ClassA;
  import com.example.Test;
  import com.example.a.ClassB;

  import com.test.ClassC;

  import org.example.ClassD;
  ```

**JavaScriptQuotes** (`JavaScriptQuoteStyle`) `clang-format 3.9` `¶`

: The JavaScriptQuoteStyle to use for JavaScript strings.

  Possible values:

  - `JSQS_Leave` (in configuration: `Leave`)
    Leave string quotes as they are.

    ```js
    string1 = "foo";
    string2 = 'bar';
    ```

  - `JSQS_Single` (in configuration: `Single`)
    Always use single quotes.

    ```js
    string1 = 'foo';
    string2 = 'bar';
    ```

  - `JSQS_Double` (in configuration: `Double`)
    Always use double quotes.

    ```js
    string1 = "foo";
    string2 = "bar";
    ```

**JavaScriptWrapImports** (`Boolean`) `clang-format 3.9` `¶`

: Whether to wrap JavaScript import/export statements.

  ```js
  true:
  import {
      VeryLongImportsAreAnnoying,
      VeryLongImportsAreAnnoying,
      VeryLongImportsAreAnnoying,
  } from "some/module.js"

  false:
  import {VeryLongImportsAreAnnoying, VeryLongImportsAreAnnoying, VeryLongImportsAreAnnoying,} from "some/module.js"
  ```

**KeepEmptyLines** (`KeepEmptyLinesStyle`) `clang-format 19` `¶`

: Which empty lines are kept.  See `MaxEmptyLinesToKeep` for how many
  consecutive empty lines are kept.

  Nested configuration flags:

  Options regarding which empty lines are kept.

  For example, the config below will remove empty lines at start of the
  file, end of the file, and start of blocks.

  ```c++
  KeepEmptyLines:
    AtEndOfBlock: false
    AtEndOfFile: false
    AtStartOfBlock: false
    AtStartOfFile: false
  ```

  - `bool AtEndOfBlock` Keep empty lines at end of a block.

    ```c++
    true:                                  false:
    if (foo) {                     vs.     if (foo) {
      bar();                                 bar();
                                           }
    }
    ```

  - `bool AtEndOfFile` Keep empty lines at end of file.

  - `bool AtStartOfBlock` Keep empty lines at start of a block.

    ```c++
    true:                                  false:
    if (foo) {                     vs.     if (foo) {
                                             bar();
      bar();                               }
    }
    ```

  - `bool AtStartOfFile` Keep empty lines at start of file.

**KeepEmptyLinesAtEOF** (`Boolean`) `clang-format 17` `¶`

: This option is **deprecated**. See `AtEndOfFile` of `KeepEmptyLines`.

**KeepEmptyLinesAtTheStartOfBlocks** (`Boolean`) `clang-format 3.7` `¶`

: This option is **deprecated**. See `AtStartOfBlock` of
  `KeepEmptyLines`.

**KeepFormFeed** (`Boolean`) `clang-format 20` `¶`

: Keep the form feed character if it's immediately preceded and followed by
  a newline. Multiple form feeds and newlines within a whitespace range are
  replaced with a single newline and form feed followed by the remaining
  newlines. (See
  www.gnu.org/prep/standards/html_node/Formatting.html#:~:text=formfeed.)

**LambdaBodyIndentation** (`LambdaBodyIndentationKind`) `clang-format 13` `¶`

: The indentation style of lambda bodies. `Signature` (the default)
  causes the lambda body to be indented one additional level relative to
  the indentation level of the signature. `OuterScope` forces the lambda
  body to be indented one additional level relative to the parent scope
  containing the lambda signature.

  Possible values:

  - `LBI_Signature` (in configuration: `Signature`)
    Align lambda body relative to the lambda signature. This is the default.

    ```c++
    someMethod(
        [](SomeReallyLongLambdaSignatureArgument foo) {
          return;
        });
    ```

  - `LBI_OuterScope` (in configuration: `OuterScope`)
    For statements within block scope, align lambda body relative to the
    indentation level of the outer scope the lambda signature resides in.

    ```c++
    someMethod(
        [](SomeReallyLongLambdaSignatureArgument foo) {
      return;
    });

    someMethod(someOtherMethod(
        [](SomeReallyLongLambdaSignatureArgument foo) {
      return;
    }));
    ```

**Language** (`LanguageKind`) `clang-format 3.5` `¶`

: The language that this format style targets.

  You can specify the language (`C`, `Cpp`, or `ObjC`) for `.h`
  files by adding a `// clang-format Language:` line before the first
  non-comment (and non-empty) line, e.g. `// clang-format Language: Cpp`.

  Possible values:

  - `LK_None` (in configuration: `None`)
    Do not use.

  - `LK_C` (in configuration: `C`)
    Should be used for C.

  - `LK_Cpp` (in configuration: `Cpp`)
    Should be used for C++.

  - `LK_CSharp` (in configuration: `CSharp`)
    Should be used for C#.

  - `LK_Java` (in configuration: `Java`)
    Should be used for Java.

  - `LK_JavaScript` (in configuration: `JavaScript`)
    Should be used for JavaScript.

  - `LK_Json` (in configuration: `Json`)
    Should be used for JSON.

  - `LK_ObjC` (in configuration: `ObjC`)
    Should be used for Objective-C, Objective-C++.

  - `LK_Proto` (in configuration: `Proto`)
    Should be used for [Protocol Buffers](https://protobuf.dev/)

  - `LK_TableGen` (in configuration: `TableGen`)
    Should be used for TableGen code.

  - `LK_TextProto` (in configuration: `TextProto`)
    Should be used for [Protocol Buffer](https://protobuf.dev/) messages in
    text format

  - `LK_Verilog` (in configuration: `Verilog`)
    Should be used for Verilog and SystemVerilog.
    https://standards.ieee.org/ieee/1800/6700/
    https://sci-hub.st/10.1109/IEEESTD.2018.8299595

**LineEnding** (`LineEndingStyle`) `clang-format 16` `¶`

: Line ending style (`\n` or `\r\n`) to use.

  Possible values:

  - `LE_LF` (in configuration: `LF`)
    Use `\n`.

  - `LE_CRLF` (in configuration: `CRLF`)
    Use `\r\n`.

  - `LE_DeriveLF` (in configuration: `DeriveLF`)
    Use `\n` unless the input has more lines ending in `\r\n`.

  - `LE_DeriveCRLF` (in configuration: `DeriveCRLF`)
    Use `\r\n` unless the input has more lines ending in `\n`.

**MacroBlockBegin** (`String`) `clang-format 3.7` `¶`

: A regular expression matching macros that start a block.

  ```c++
  # With:
  MacroBlockBegin: "^NS_MAP_BEGIN|\
  NS_TABLE_HEAD$"
  MacroBlockEnd: "^\
  NS_MAP_END|\
  NS_TABLE_.*_END$"

  NS_MAP_BEGIN
    foo();
  NS_MAP_END

  NS_TABLE_HEAD
    bar();
  NS_TABLE_FOO_END

  # Without:
  NS_MAP_BEGIN
  foo();
  NS_MAP_END

  NS_TABLE_HEAD
  bar();
  NS_TABLE_FOO_END
  ```

**MacroBlockEnd** (`String`) `clang-format 3.7` `¶`

: A regular expression matching macros that end a block.

**Macros** (`List of Strings`) `clang-format 17` `¶`

: A list of macros of the form `<definition>=<expansion>` .

  Code will be parsed with macros expanded, in order to determine how to
  interpret and format the macro arguments.

  For example, the code:

  ```c++
  A(a*b);
  ```

  will usually be interpreted as a call to a function A, and the
  multiplication expression will be formatted as `a * b`.

  If we specify the macro definition:

  ```yaml
  Macros:
  - A(x)=x
  ```

  the code will now be parsed as a declaration of the variable b of type a*,
  and formatted as `a* b` (depending on pointer-binding rules).

  Features and restrictions:

  - Both function-like macros and object-like macros are supported.
  - Macro arguments must be used exactly once in the expansion.
  - No recursive expansion; macros referencing other macros will be
    ignored.
  - Overloading by arity is supported: for example, given the macro
    definitions A=x, A()=y, A(a)=a

  ```c++
  A; -> x;
  A(); -> y;
  A(z); -> z;
  A(a, b); // will not be expanded.
  ```

**MacrosSkippedByRemoveParentheses** (`List of Strings`) `clang-format 21` `¶`

: A vector of function-like macros whose invocations should be skipped by
  `RemoveParentheses`.

**MainIncludeChar** (`MainIncludeCharDiscriminator`) `clang-format 19` `¶`

: When guessing whether a #include is the "main" include, only the include
  directives that use the specified character are considered.

  Possible values:

  - `MICD_Quote` (in configuration: `Quote`)
    Main include uses quotes: `#include "foo.hpp"` (the default).

  - `MICD_AngleBracket` (in configuration: `AngleBracket`)
    Main include uses angle brackets: `#include <foo.hpp>`.

  - `MICD_Any` (in configuration: `Any`)
    Main include uses either quotes or angle brackets.

**MaxEmptyLinesToKeep** (`Unsigned`) `clang-format 3.7` `¶`

: The maximum number of consecutive empty lines to keep.

  ```c++
  MaxEmptyLinesToKeep: 1         vs.     MaxEmptyLinesToKeep: 0
  int f() {                              int f() {
    int = 1;                                 int i = 1;
                                             i = foo();
    i = foo();                               return i;
                                         }
    return i;
  }
  ```

**NamespaceIndentation** (`NamespaceIndentationKind`) `clang-format 3.7` `¶`

: The indentation used for namespaces.

  Possible values:

  - `NI_None` (in configuration: `None`)
    Don't indent in namespaces.

    ```c++
    namespace out {
    int i;
    namespace in {
    int i;
    }
    }
    ```

  - `NI_Inner` (in configuration: `Inner`)
    Indent only in inner namespaces (nested in other namespaces).

    ```c++
    namespace out {
    int i;
    namespace in {
      int i;
    }
    }
    ```

  - `NI_All` (in configuration: `All`)
    Indent in all namespaces.

    ```c++
    namespace out {
      int i;
      namespace in {
        int i;
      }
    }
    ```

  - `NI_NonAnonymous` (in configuration: `NonAnonymous`)
    Indent in Non-anonymous namespaces.

    ```c++
    namespace out {
      int i;
      namespace {
      int i;
      }
    }
    ```

**NamespaceMacros** (`List of Strings`) `clang-format 9` `¶`

: A vector of macros which are used to open namespace blocks.

  These are expected to be macros of the form:

  ```c++
  NAMESPACE(<namespace-name>, ...) {
    <namespace-content>
  }
  ```

  For example: TESTSUITE

**NumericLiteralCase** (`NumericLiteralCaseStyle`) `clang-format 22` `¶`

: Capitalization style for numeric literals.

  Nested configuration flags:

  Separate control for each numeric literal component.

  For example, the config below will leave exponent letters alone, reformat
  hexadecimal digits in lowercase, reformat numeric literal prefixes in
  uppercase, and reformat suffixes in lowercase.

  ```c++
  NumericLiteralCase:
    ExponentLetter: Leave
    HexDigit: Lower
    Prefix: Upper
    Suffix: Lower
  ```

  - `NumericLiteralComponentStyle ExponentLetter`
    Format floating point exponent separator letter case.

    ```c++
    float a = 6.02e23 + 1.0E10; // Leave
    float a = 6.02E23 + 1.0E10; // Upper
    float a = 6.02e23 + 1.0e10; // Lower
    ```

    Possible values:

    - `NLCS_Leave` (in configuration: `Leave`)
      Leave this component of the literal as is.

    - `NLCS_Upper` (in configuration: `Upper`)
      Format this component with uppercase characters.

    - `NLCS_Lower` (in configuration: `Lower`)
      Format this component with lowercase characters.

  - `NumericLiteralComponentStyle HexDigit`
    Format hexadecimal digit case.

    ```c++
    a = 0xaBcDeF; // Leave
    a = 0xABCDEF; // Upper
    a = 0xabcdef; // Lower
    ```

    Possible values:

    - `NLCS_Leave` (in configuration: `Leave`)
      Leave this component of the literal as is.

    - `NLCS_Upper` (in configuration: `Upper`)
      Format this component with uppercase characters.

    - `NLCS_Lower` (in configuration: `Lower`)
      Format this component with lowercase characters.

  - `NumericLiteralComponentStyle Prefix`
    Format integer prefix case.

    ```c++
    a = 0XF0 | 0b1; // Leave
    a = 0XF0 | 0B1; // Upper
    a = 0xF0 | 0b1; // Lower
    ```

    Possible values:

    - `NLCS_Leave` (in configuration: `Leave`)
      Leave this component of the literal as is.

    - `NLCS_Upper` (in configuration: `Upper`)
      Format this component with uppercase characters.

    - `NLCS_Lower` (in configuration: `Lower`)
      Format this component with lowercase characters.

  - `NumericLiteralComponentStyle Suffix`
    Format suffix case. This option excludes case-sensitive reserved
    suffixes, such as `min` in C++.

    ```c++
    a = 1uLL; // Leave
    a = 1ULL; // Upper
    a = 1ull; // Lower
    ```

    Possible values:

    - `NLCS_Leave` (in configuration: `Leave`)
      Leave this component of the literal as is.

    - `NLCS_Upper` (in configuration: `Upper`)
      Format this component with uppercase characters.

    - `NLCS_Lower` (in configuration: `Lower`)
      Format this component with lowercase characters.

**ObjCBinPackProtocolList** (`BinPackStyle`) `clang-format 7` `¶`

: Controls bin-packing Objective-C protocol conformance list
  items into as few lines as possible when they go over `ColumnLimit`.

  If `Auto` (the default), delegates to the value in
  `BinPackParameters`. If that is `BinPack`, bin-packs Objective-C
  protocol conformance list items into as few lines as possible
  whenever they go over `ColumnLimit`.

  If `Always`, always bin-packs Objective-C protocol conformance
  list items into as few lines as possible whenever they go over
  `ColumnLimit`.

  If `Never`, lays out Objective-C protocol conformance list items
  onto individual lines whenever they go over `ColumnLimit`.

  ```objc
  Always (or Auto, if BinPackParameters==BinPack):
  @interface ccccccccccccc () <
      ccccccccccccc, ccccccccccccc,
      ccccccccccccc, ccccccccccccc> {
  }

  Never (or Auto, if BinPackParameters!=BinPack):
  @interface ddddddddddddd () <
      ddddddddddddd,
      ddddddddddddd,
      ddddddddddddd,
      ddddddddddddd> {
  }
  ```

  Possible values:

  - `BPS_Auto` (in configuration: `Auto`)
    Automatically determine parameter bin-packing behavior.

  - `BPS_Always` (in configuration: `Always`)
    Always bin-pack parameters.

  - `BPS_Never` (in configuration: `Never`)
    Never bin-pack parameters.

**ObjCBlockIndentWidth** (`Unsigned`) `clang-format 3.7` `¶`

: The number of characters to use for indentation of ObjC blocks.

  ```objc
  ObjCBlockIndentWidth: 4

  [operation setCompletionBlock:^{
      [self onOperationDone];
  }];
  ```

**ObjCBreakBeforeNestedBlockParam** (`Boolean`) `clang-format 11` `¶`

: Break parameters list into lines when there is nested block
  parameters in a function call.

  ```c++
  false:
   - (void)_aMethod
   {
       [self.test1 t:self w:self callback:^(typeof(self) self, NSNumber
       *u, NSNumber *v) {
           u = c;
       }]
   }
   true:
   - (void)_aMethod
   {
      [self.test1 t:self
                   w:self
          callback:^(typeof(self) self, NSNumber *u, NSNumber *v) {
               u = c;
           }]
   }
  ```

**ObjCPropertyAttributeOrder** (`List of Strings`) `clang-format 18` `¶`

: The order in which ObjC property attributes should appear.

  Attributes in code will be sorted in the order specified. Any attributes
  encountered that are not mentioned in this array will be sorted last, in
  stable order. Comments between attributes will leave the attributes
  untouched.

  Using this option could lead to incorrect code formatting due to
  clang-format's lack of complete semantic information. As such, extra
  care should be taken to review code changes made by this option.

  ```yaml
  ObjCPropertyAttributeOrder: [
      class, direct,
      atomic, nonatomic,
      assign, retain, strong, copy, weak, unsafe_unretained,
      readonly, readwrite, getter, setter,
      nullable, nonnull, null_resettable, null_unspecified
  ]
  ```

**ObjCSpaceAfterMethodDeclarationPrefix** (`Boolean`) `clang-format 23` `¶`

: Add or remove a space between the '-'/'+' and the return type in
  Objective-C method declarations. i.e

  ```objc
  false:                      true:

  -(void)method      vs.      - (void)method
  ```

**ObjCSpaceAfterProperty** (`Boolean`) `clang-format 3.7` `¶`

: Add a space after `@property` in Objective-C, i.e. use
  `@property (readonly)` instead of `@property(readonly)`.

**ObjCSpaceBeforeProtocolList** (`Boolean`) `clang-format 3.7` `¶`

: Add a space in front of an Objective-C protocol list, i.e. use
  `Foo <Protocol>` instead of `Foo<Protocol>`.

**OneLineFormatOffRegex** (`String`) `clang-format 21` `¶`

: A regular expression that describes markers for turning formatting off for
  one line. If it matches a comment that is the only token of a line,
  clang-format skips the comment and the next line. Otherwise, clang-format
  skips lines containing a matched token.

  This option does not apply to `IntegerLiteralSeparator` and
  `NumericLiteralCase`.

  ```c++
  // OneLineFormatOffRegex: ^(// NOLINT|logger$)
  // results in the output below:
  int a;
  int b ;  // NOLINT
  int c;
   // NOLINTNEXTLINE
  int d ;
  int e;
  s = "// NOLINT";
   logger() ;
  logger2();
  my_logger();
  ```

**PPIndentWidth** (`Integer`) `clang-format 13` `¶`

: The number of columns to use for indentation of preprocessor statements.
  When set to -1 (default) `IndentWidth` is used also for preprocessor
  statements.

  ```c++
  PPIndentWidth: 1

  #ifdef __linux__
  # define FOO
  #else
  # define BAR
  #endif
  ```

**PackArguments** (`PackArgumentsStyle`) `clang-format 23` `¶`

: Options related to packing arguments of function calls.

  Nested configuration flags:

  Options related to packing arguments of function calls.

  - `BinPackArgumentsStyle BinPack` `clang-format 3.7`

    The bin pack arguments style to use.

    Possible values:

    - `BPAS_BinPack` (in configuration: `BinPack`)
      Bin-pack arguments.

      ```c++
      void f() {
        f(aaaaaaaaaaaaaaaaaaaa, aaaaaaaaaaaaaaaaaaaa,
          aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa);
      }
      ```

    - `BPAS_OnePerLine` (in configuration: `OnePerLine`)
      Put all arguments on the current line if they fit.
      Otherwise, put each one on its own line.

      ```c++
      void f() {
        f(aaaaaaaaaaaaaaaaaaaa,
          aaaaaaaaaaaaaaaaaaaa,
          aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa);
      }
      ```

    - `BPAS_UseBreakAfter` (in configuration: `UseBreakAfter`)
      Use the `BreakAfter` option to handle argument packing instead.
      If the `BreakAfter` limit is not exceeded, behave like `BinPack`.

  - `unsigned BreakAfter` `clang-format 23` An argument list with more arguments than the specified number will be
    formatted with one argument per line. This option must be used with
    `BinPack: UseBreakAfter`.

    ```c++
    PackArguments:
      BinPack: UseBreakAfter
      BreakAfter: 3

    void f() {
      foo(1);

      bar(1, 2, 3);

      baz(1,
          2,
          3,
          4);
    }
    ```

**PackConstructorInitializers** (`PackConstructorInitializersStyle`) `clang-format 14` `¶`

: The pack constructor initializers style to use.

  Possible values:

  - `PCIS_Never` (in configuration: `Never`)
    Always put each constructor initializer on its own line.

    ```c++
    Constructor()
        : a(),
          b()
    ```

  - `PCIS_BinPack` (in configuration: `BinPack`)
    Bin-pack constructor initializers.

    ```c++
    Constructor()
        : aaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbb(),
          cccccccccccccccccccc()
    ```

  - `PCIS_CurrentLine` (in configuration: `CurrentLine`)
    Put all constructor initializers on the current line if they fit.
    Otherwise, put each one on its own line.

    ```c++
    Constructor() : a(), b()

    Constructor()
        : aaaaaaaaaaaaaaaaaaaa(),
          bbbbbbbbbbbbbbbbbbbb(),
          ddddddddddddd()
    ```

  - `PCIS_NextLine` (in configuration: `NextLine`)
    Same as `PCIS_CurrentLine` except that if all constructor initializers
    do not fit on the current line, try to fit them on the next line.

    ```c++
    Constructor() : a(), b()

    Constructor()
        : aaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbb(), ddddddddddddd()

    Constructor()
        : aaaaaaaaaaaaaaaaaaaa(),
          bbbbbbbbbbbbbbbbbbbb(),
          cccccccccccccccccccc()
    ```

  - `PCIS_NextLineOnly` (in configuration: `NextLineOnly`)
    Put all constructor initializers on the next line if they fit.
    Otherwise, put each one on its own line.

    ```c++
    Constructor()
        : a(), b()

    Constructor()
        : aaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbb(), ddddddddddddd()

    Constructor()
        : aaaaaaaaaaaaaaaaaaaa(),
          bbbbbbbbbbbbbbbbbbbb(),
          cccccccccccccccccccc()
    ```

**PackParameters** (`PackParametersStyle`) `clang-format 23` `¶`

: Options related to packing parameters of function declarations and
  definitions.

  Nested configuration flags:

  Options related to packing parameters of function declarations and
  definitions.

  - `BinPackParametersStyle BinPack` `clang-format 3.7`

    The bin pack parameters style to use.

    Possible values:

    - `BPPS_BinPack` (in configuration: `BinPack`)
      Bin-pack parameters.

      ```c++
      void f(int a, int bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
             int ccccccccccccccccccccccccccccccccccccccccccc);
      ```

    - `BPPS_OnePerLine` (in configuration: `OnePerLine`)
      Put all parameters on the current line if they fit.
      Otherwise, put each one on its own line.

      ```c++
      void f(int a, int b, int c);

      void f(int a,
             int b,
             int ccccccccccccccccccccccccccccccccccccc);
      ```

    - `BPPS_AlwaysOnePerLine` (in configuration: `AlwaysOnePerLine`)
      Always put each parameter on its own line.

      ```c++
      void f(int a,
             int b,
             int c);
      ```

    - `BPPS_UseBreakAfter` (in configuration: `UseBreakAfter`)
      Use the `BreakAfter` option to handle parameter packing instead.
      If the `BreakAfter` limit is not exceeded, behave like `BinPack`.

  - `unsigned BreakAfter` `clang-format 23` A parameter list with more parameters than the specified number will be
    formatted with one parameter per line. This option must be used with
    `BinPack: UseBreakAfter`.

    ```c++
    PackParameters:
      BinPack: UseBreakAfter
      BreakAfter: 3

    void foo(int a);

    void bar(int a, int b, int c);

    void baz(int a,
             int b,
             int c,
             int d);
    ```

**PenaltyBreakAssignment** (`Unsigned`) `clang-format 5` `¶`

: The penalty for breaking around an assignment operator.

**PenaltyBreakBeforeFirstCallParameter** (`Unsigned`) `clang-format 3.7` `¶`

: The penalty for breaking a function call after `call(`.

**PenaltyBreakBeforeMemberAccess** (`Unsigned`) `clang-format 20` `¶`

: The penalty for breaking before a member access operator (`.`, `->`).

**PenaltyBreakComment** (`Unsigned`) `clang-format 3.7` `¶`

: The penalty for each line break introduced inside a comment.

**PenaltyBreakFirstLessLess** (`Unsigned`) `clang-format 3.7` `¶`

: The penalty for breaking before the first `<<`.

**PenaltyBreakOpenParenthesis** (`Unsigned`) `clang-format 14` `¶`

: The penalty for breaking after `(`.

**PenaltyBreakScopeResolution** (`Unsigned`) `clang-format 18` `¶`

: The penalty for breaking after `::`.

**PenaltyBreakString** (`Unsigned`) `clang-format 3.7` `¶`

: The penalty for each line break introduced inside a string literal.

**PenaltyBreakTemplateDeclaration** (`Unsigned`) `clang-format 7` `¶`

: The penalty for breaking after template declaration.

**PenaltyExcessCharacter** (`Unsigned`) `clang-format 3.7` `¶`

: The penalty for each character outside of the column limit.

**PenaltyIndentedWhitespace** (`Unsigned`) `clang-format 12` `¶`

: Penalty for each character of whitespace indentation
  (counted relative to leading non-whitespace column).

**PenaltyReturnTypeOnItsOwnLine** (`Unsigned`) `clang-format 3.7` `¶`

: Penalty for putting the return type of a function onto its own line.

**PointerAlignment** (`PointerAlignmentStyle`) `clang-format 3.7` `¶`

: Pointer and reference alignment style.

  Possible values:

  - `PAS_Left` (in configuration: `Left`)
    Align pointer to the left.

    ```c++
    int* a;
    ```

  - `PAS_Right` (in configuration: `Right`)
    Align pointer to the right.

    ```c++
    int *a;
    ```

  - `PAS_Middle` (in configuration: `Middle`)
    Align pointer in the middle.

    ```c++
    int * a;
    ```

**QualifierAlignment** (`QualifierAlignmentStyle`) `clang-format 14` `¶`

: Different ways to arrange specifiers and qualifiers (e.g. const/volatile).

  Setting `QualifierAlignment`  to something other than `Leave`, COULD
  lead to incorrect code formatting due to incorrect decisions made due to
  clang-formats lack of complete semantic information.
  As such extra care should be taken to review code changes made by the use
  of this option.

  Possible values:

  - `QAS_Leave` (in configuration: `Leave`)
    Don't change specifiers/qualifiers to either Left or Right alignment
    (default).

    ```c++
    int const a;
    const int *a;
    ```

  - `QAS_Left` (in configuration: `Left`)
    Change specifiers/qualifiers to be left-aligned.

    ```c++
    const int a;
    const int *a;
    ```

  - `QAS_Right` (in configuration: `Right`)
    Change specifiers/qualifiers to be right-aligned.

    ```c++
    int const a;
    int const *a;
    ```

  - `QAS_Custom` (in configuration: `Custom`)
    Change specifiers/qualifiers to be aligned based on `QualifierOrder`.
    With:

    ```yaml
    QualifierOrder: [inline, static, type, const]
    ```

    ```c++

    int const a;
    int const *a;
    ```

**QualifierOrder** (`List of Strings`) `clang-format 14` `¶`

: The order in which the qualifiers appear.
  The order is an array that can contain any of the following:

    - `const`
    - `inline`
    - `static`
    - `friend`
    - `constexpr`
    - `volatile`
    - `restrict`
    - `typedef`
    - `consteval`
    - `constinit`
    - `thread_local`
    - `extern`
    - `mutable`
    - `signed`
    - `unsigned`
    - `long`
    - `short`
    - `explicit`
    - `type`

  It must contain `type`.

  Items to the left of `type` will be placed to the left of the type and
  aligned in the order supplied. Items to the right of `type` will be
  placed to the right of the type and aligned in the order supplied.
  If only one of `signed` and `unsigned` is specified, both are placed at
  that position. The same applies to `long` and `short`. Specifying both
  members of a pair allows them to be placed independently.

  ```yaml
  QualifierOrder: [inline, static, type, const, volatile]
  ```

**RawStringFormats** (`List of RawStringFormats`) `clang-format 6` `¶`

: Defines hints for detecting supported languages code blocks in raw
  strings.

  A raw string with a matching delimiter or a matching enclosing function
  name will be reformatted assuming the specified language based on the
  style for that language defined in the .clang-format file. If no style has
  been defined in the .clang-format file for the specific language, a
  predefined style given by `BasedOnStyle` is used. If `BasedOnStyle` is
  not found, the formatting is based on `LLVM` style. A matching delimiter
  takes precedence over a matching enclosing function name for determining
  the language of the raw string contents.

  If a canonical delimiter is specified, occurrences of other delimiters for
  the same language will be updated to the canonical if possible.

  There should be at most one specification per language and each delimiter
  and enclosing function should not occur in multiple specifications.

  To configure this in the .clang-format file, use:

  ```yaml
  RawStringFormats:
    - Language: TextProto
        Delimiters:
          - pb
          - proto
        EnclosingFunctions:
          - PARSE_TEXT_PROTO
        BasedOnStyle: google
    - Language: Cpp
        Delimiters:
          - cc
          - cpp
        BasedOnStyle: LLVM
        CanonicalDelimiter: cc
  ```

**ReferenceAlignment** (`ReferenceAlignmentStyle`) `clang-format 13` `¶`

: Reference alignment style (overrides `PointerAlignment` for references).

  Possible values:

  - `RAS_Pointer` (in configuration: `Pointer`)
    Align reference like `PointerAlignment`.

  - `RAS_Left` (in configuration: `Left`)
    Align reference to the left.

    ```c++
    int& a;
    ```

  - `RAS_Right` (in configuration: `Right`)
    Align reference to the right.

    ```c++
    int &a;
    ```

  - `RAS_Middle` (in configuration: `Middle`)
    Align reference in the middle.

    ```c++
    int & a;
    ```

**ReflowComments** (`ReflowCommentsStyle`) `clang-format 3.8` `¶`

: Comment reformatting style.

  Possible values:

  - `RCS_Never` (in configuration: `Never`)
    Leave comments untouched.

    ```c++
    // veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of information
    /* second veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of information */
    /* third veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of information
         - and a misaligned second line */
    ```

  - `RCS_IndentOnly` (in configuration: `IndentOnly`)
    Only apply indentation rules, moving comments left or right, without
    changing formatting inside the comments.

    ```c++
    // veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of information
    /* second veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of information */
    /* third veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of information
     - and a misaligned second line */
    ```

  - `RCS_Always` (in configuration: `Always`)
    Apply indentation rules and reflow long comments into new lines, trying
    to obey the `ColumnLimit`.

    ```c++
    // veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of
    // information
    /* second veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of
     - information */
    /* third veryVeryVeryVeryVeryVeryVeryVeryVeryVeryVeryLongComment with plenty of
     - information and a misaligned second line */
    ```

**RemoveBracesLLVM** (`Boolean`) `clang-format 14` `¶`

: Remove optional braces of control statements (`if`, `else`, `for`,
  and `while`) in C++ according to the LLVM coding style.

  This option will be renamed and expanded to support other styles.

  Setting this option to `true` could lead to incorrect code formatting
  due to clang-format's lack of complete semantic information. As such,
  extra care should be taken to review code changes made by this option.

  ```c++
  false:                                     true:

  if (isa<FunctionDecl>(D)) {        vs.     if (isa<FunctionDecl>(D))
    handleFunctionDecl(D);                     handleFunctionDecl(D);
  } else if (isa<VarDecl>(D)) {              else if (isa<VarDecl>(D))
    handleVarDecl(D);                          handleVarDecl(D);
  }

  if (isa<VarDecl>(D)) {             vs.     if (isa<VarDecl>(D)) {
    for (auto *A : D.attrs()) {                for (auto *A : D.attrs())
      if (shouldProcessAttr(A)) {                if (shouldProcessAttr(A))
        handleAttr(A);                             handleAttr(A);
      }                                      }
    }
  }

  if (isa<FunctionDecl>(D)) {        vs.     if (isa<FunctionDecl>(D))
    for (auto *A : D.attrs()) {                for (auto *A : D.attrs())
      handleAttr(A);                             handleAttr(A);
    }
  }

  if (auto *D = (T)(D)) {            vs.     if (auto *D = (T)(D)) {
    if (shouldProcess(D)) {                    if (shouldProcess(D))
      handleVarDecl(D);                          handleVarDecl(D);
    } else {                                   else
      markAsIgnored(D);                          markAsIgnored(D);
    }                                        }
  }

  if (a) {                           vs.     if (a)
    b();                                       b();
  } else {                                   else if (c)
    if (c) {                                   d();
      d();                                   else
    } else {                                   e();
      e();
    }
  }
  ```

**RemoveEmptyLinesInUnwrappedLines** (`Boolean`) `clang-format 20` `¶`

: Remove empty lines within unwrapped lines.

  ```c++
  false:                            true:

  int c                  vs.        int c = a + b;

      = a + b;

  enum : unsigned        vs.        enum : unsigned {
                                      AA = 0,
  {                                   BB
    AA = 0,                         } myEnum;
    BB
  } myEnum;

  while (                vs.        while (true) {
                                    }
      true) {
  }
  ```

**RemoveParentheses** (`RemoveParenthesesStyle`) `clang-format 17` `¶`

: Remove redundant parentheses.

  Setting this option to any value other than `Leave` could lead to
  incorrect code formatting due to clang-format's lack of complete semantic
  information. As such, extra care should be taken to review code changes
  made by this option.

  Possible values:

  - `RPS_Leave` (in configuration: `Leave`)
    Do not remove parentheses.

    ```c++
    class __declspec((dllimport)) X {};
    co_return (((0)));
    return ((a + b) - ((c + d)));
    ```

  - `RPS_MultipleParentheses` (in configuration: `MultipleParentheses`)
    Replace multiple parentheses with single parentheses.

    ```c++
    class __declspec(dllimport) X {};
    co_return (0);
    return ((a + b) - (c + d));
    ```

  - `RPS_ReturnStatement` (in configuration: `ReturnStatement`)
    Also remove parentheses enclosing the expression in a
    `return`/`co_return` statement.

    ```c++
    class __declspec(dllimport) X {};
    co_return 0;
    return (a + b) - (c + d);
    ```

**RemoveSemicolon** (`Boolean`) `clang-format 16` `¶`

: Remove semicolons after the closing braces of functions and
  constructors/destructors.

  Setting this option to `true` could lead to incorrect code formatting
  due to clang-format's lack of complete semantic information. As such,
  extra care should be taken to review code changes made by this option.

  ```c++
  false:                                     true:

  int max(int a, int b) {                    int max(int a, int b) {
    return a > b ? a : b;                      return a > b ? a : b;
  };                                         }

  ```

**RequiresClausePosition** (`RequiresClausePositionStyle`) `clang-format 15` `¶`

: The position of the `requires` clause.

  Possible values:

  - `RCPS_OwnLine` (in configuration: `OwnLine`)
    Always put the `requires` clause on its own line (possibly followed by
    a semicolon).

    ```c++
    template <typename T>
      requires C<T>
    struct Foo {...

    template <typename T>
    void bar(T t)
      requires C<T>;

    template <typename T>
      requires C<T>
    void bar(T t) {...

    template <typename T>
    void baz(T t)
      requires C<T>
    {...
    ```

  - `RCPS_OwnLineWithBrace` (in configuration: `OwnLineWithBrace`)
    As with `OwnLine`, except, unless otherwise prohibited, place a
    following open brace (of a function definition) to follow on the same
    line.

    ```c++
    void bar(T t)
      requires C<T> {
      return;
    }

    void bar(T t)
      requires C<T> {}

    template <typename T>
      requires C<T>
    void baz(T t) {
      ...
    ```

  - `RCPS_WithPreceding` (in configuration: `WithPreceding`)
    Try to put the clause together with the preceding part of a declaration.
    For class templates: stick to the template declaration.
    For function templates: stick to the template declaration.
    For function declaration followed by a requires clause: stick to the
    parameter list.

    ```c++
    template <typename T> requires C<T>
    struct Foo {...

    template <typename T> requires C<T>
    void bar(T t) {...

    template <typename T>
    void baz(T t) requires C<T>
    {...
    ```

  - `RCPS_WithFollowing` (in configuration: `WithFollowing`)
    Try to put the `requires` clause together with the class or function
    declaration.

    ```c++
    template <typename T>
    requires C<T> struct Foo {...

    template <typename T>
    requires C<T> void bar(T t) {...

    template <typename T>
    void baz(T t)
    requires C<T> {...
    ```

  - `RCPS_SingleLine` (in configuration: `SingleLine`)
    Try to put everything in the same line if possible. Otherwise normal
    line breaking rules take over.

    ```c++
    // Fitting:
    template <typename T> requires C<T> struct Foo {...

    template <typename T> requires C<T> void bar(T t) {...

    template <typename T> void bar(T t) requires C<T> {...

    // Not fitting, one possible example:
    template <typename LongName>
    requires C<LongName>
    struct Foo {...

    template <typename LongName>
    requires C<LongName>
    void bar(LongName ln) {

    template <typename LongName>
    void bar(LongName ln)
        requires C<LongName> {
    ```

**RequiresExpressionIndentation** (`RequiresExpressionIndentationKind`) `clang-format 16` `¶`

: The indentation used for requires expression bodies.

  Possible values:

  - `REI_OuterScope` (in configuration: `OuterScope`)
    Align requires expression body relative to the indentation level of the
    outer scope the requires expression resides in.
    This is the default.

    ```c++
    template <typename T>
    concept C = requires(T t) {
      ...
    }
    ```

  - `REI_Keyword` (in configuration: `Keyword`)
    Align requires expression body relative to the `requires` keyword.

    ```c++
    template <typename T>
    concept C = requires(T t) {
                  ...
                }
    ```

**SeparateDefinitionBlocks** (`SeparateDefinitionStyle`) `clang-format 14` `¶`

: Specifies the use of empty lines to separate definition blocks, including
  classes, structs, enums, and functions.

  ```c++
  Never                  v.s.     Always
  #include <cstring>              #include <cstring>
  struct Foo {
    int a, b, c;                  struct Foo {
  };                                int a, b, c;
  namespace Ns {                  };
  class Bar {
  public:                         namespace Ns {
    struct Foobar {               class Bar {
      int a;                      public:
      int b;                        struct Foobar {
    };                                int a;
  private:                            int b;
    int t;                          };
    int method1() {
      // ...                      private:
    }                               int t;
    enum List {
      ITEM1,                        int method1() {
      ITEM2                           // ...
    };                              }
    template<typename T>
    int method2(T x) {              enum List {
      // ...                          ITEM1,
    }                                 ITEM2
    int i, j, k;                    };
    int method3(int par) {
      // ...                        template<typename T>
    }                               int method2(T x) {
  };                                  // ...
  class C {};                       }
  }
                                    int i, j, k;

                                    int method3(int par) {
                                      // ...
                                    }
                                  };

                                  class C {};
                                  }
  ```

  Possible values:

  - `SDS_Leave` (in configuration: `Leave`)
    Leave definition blocks as they are.

  - `SDS_Always` (in configuration: `Always`)
    Insert an empty line between definition blocks.

  - `SDS_Never` (in configuration: `Never`)
    Remove any empty line between definition blocks.

**ShortNamespaceLines** (`Unsigned`) `clang-format 13` `¶`

: The maximal number of unwrapped lines that a short namespace spans.
  Defaults to 1.

  This determines the maximum length of short namespaces by counting
  unwrapped lines (i.e. containing neither opening nor closing
  namespace brace) and makes `FixNamespaceComments` omit adding
  end comments for those.

  ```c++
  ShortNamespaceLines: 1     vs.     ShortNamespaceLines: 0
  namespace a {                      namespace a {
    int foo;                           int foo;
  }                                  } // namespace a

  ShortNamespaceLines: 1     vs.     ShortNamespaceLines: 0
  namespace b {                      namespace b {
    int foo;                           int foo;
    int bar;                           int bar;
  } // namespace b                   } // namespace b
  ```

**SkipMacroDefinitionBody** (`Boolean`) `clang-format 18` `¶`

: Do not format macro definition body.

**SortIncludes** (`SortIncludesOptions`) `clang-format 3.8` `¶`

: Controls if and how clang-format will sort `#includes`.

  Nested configuration flags:

  Includes sorting options.

  - `bool Enabled` If `true`, includes are sorted based on the other suboptions below.
    (`Never` is deprecated by `Enabled: false`.)

  - `bool IgnoreCase` Whether or not includes are sorted in a case-insensitive fashion.
    (`CaseSensitive` and `CaseInsensitive` are deprecated by
    `IgnoreCase: false` and `IgnoreCase: true`, respectively.)

    ```c++
    true:                      false:
    #include "A/B.h"    vs.    #include "A/B.h"
    #include "A/b.h"           #include "A/b.h"
    #include "a/b.h"           #include "B/A.h"
    #include "B/A.h"           #include "B/a.h"
    #include "B/a.h"           #include "a/b.h"
    ```

  - `bool IgnoreExtension` When sorting includes in each block, only take file extensions into
    account if two includes compare equal otherwise.

    ```c++
    true:                          false:
    # include "A.h"         vs.    # include "A-util.h"
    # include "A.inc"              # include "A.h"
    # include "A-util.h"           # include "A.inc"
    ```

  - `bool Natural` Whether or not includes are sorted by natural ordering i.e., whether
    embedded runs of digits are compared as numbers rather than sequences of
    characters.

    ```c++
    true:                      false:
    #include "A2.h"     vs.    #include "A10.h"
    #include "A10.h"           #include "A2.h"
    ```

  - `bool FilesBeforeFolders` When `true`, sort includes so that files in a directory appear
    before subdirectories at each level, recursively. Within a level,
    files and folders are each sorted alphabetically.
    When `false` (default), sorts includes purely alphabetically.

    This option is a secondary sort key within each `Priority` group
    defined by `IncludeCategories`. Includes in different `Priority`
    groups are still separated by that primary ordering.

    ```c++
    true:                             false (default):
    #include "x.h"             vs.    #include "bar/alpha/e.h"
    #include "y.h"                    #include "bar/alpha/f.h"
    #include "z.h"                    #include "bar/beta/d.h"
    #include "bar/g.h"                #include "bar/g.h"
    #include "bar/h.h"                #include "bar/h.h"
    #include "bar/i.h"                #include "bar/i.h"
    #include "bar/alpha/e.h"          #include "foo/a.h"
    #include "bar/alpha/f.h"          #include "x.h"
    #include "bar/beta/d.h"           #include "y.h"
    #include "foo/a.h"                #include "z.h"
    ```

**SortJavaStaticImport** (`SortJavaStaticImportOptions`) `clang-format 12` `¶`

: When sorting Java imports, by default static imports are placed before
  non-static imports. If `JavaStaticImportAfterImport` is `After`,
  static imports are placed after non-static imports.

  Possible values:

  - `SJSIO_Before` (in configuration: `Before`)
    Static imports are placed before non-static imports.

    ```java
    import static org.example.function1;

    import org.example.ClassA;
    ```

  - `SJSIO_After` (in configuration: `After`)
    Static imports are placed after non-static imports.

    ```java
    import org.example.ClassA;

    import static org.example.function1;
    ```

**SortUsingDeclarations** (`SortUsingDeclarationsOptions`) `clang-format 5` `¶`

: Controls if and how clang-format will sort using declarations.

  Possible values:

  - `SUD_Never` (in configuration: `Never`)
    Using declarations are never sorted.

    ```c++
    using std::chrono::duration_cast;
    using std::move;
    using boost::regex;
    using boost::regex_constants::icase;
    using std::string;
    ```

  - `SUD_Lexicographic` (in configuration: `Lexicographic`)
    Using declarations are sorted in the order defined as follows:
    Split the strings by `::` and discard any initial empty strings. Sort
    the lists of names lexicographically, and within those groups, names are
    in case-insensitive lexicographic order.

    ```c++
    using boost::regex;
    using boost::regex_constants::icase;
    using std::chrono::duration_cast;
    using std::move;
    using std::string;
    ```

  - `SUD_LexicographicNumeric` (in configuration: `LexicographicNumeric`)
    Using declarations are sorted in the order defined as follows:
    Split the strings by `::` and discard any initial empty strings. The
    last element of each list is a non-namespace name; all others are
    namespace names. Sort the lists of names lexicographically, where the
    sort order of individual names is that all non-namespace names come
    before all namespace names, and within those groups, names are in
    case-insensitive lexicographic order.

    ```c++
    using boost::regex;
    using boost::regex_constants::icase;
    using std::move;
    using std::string;
    using std::chrono::duration_cast;
    ```

**SpaceAfterCStyleCast** (`Boolean`) `clang-format 3.5` `¶`

: If `true`, a space is inserted after C style casts.

  ```c++
  true:                                  false:
  (int) i;                       vs.     (int)i;
  ```

**SpaceAfterLogicalNot** (`Boolean`) `clang-format 9` `¶`

: If `true`, a space is inserted after the logical not operator (`!`).

  ```c++
  true:                                  false:
  ! someExpression();            vs.     !someExpression();
  ```

**SpaceAfterOperatorKeyword** (`Boolean`) `clang-format 21` `¶`

: If `true`, a space will be inserted after the `operator` keyword.

  ```c++
  true:                                false:
  bool operator ==(int a);     vs.     bool operator==(int a);
  ```

**SpaceAfterTemplateKeyword** (`Boolean`) `clang-format 4` `¶`

: If `true`, a space will be inserted after the `template` keyword.

  ```c++
  true:                                  false:
  template <int> void foo();     vs.     template<int> void foo();
  ```

**SpaceAroundPointerQualifiers** (`SpaceAroundPointerQualifiersStyle`) `clang-format 12` `¶`

: Defines in which cases to put a space before or after pointer qualifiers

  Possible values:

  - `SAPQ_Default` (in configuration: `Default`)
    Don't ensure spaces around pointer qualifiers and use PointerAlignment
    instead.

    ```c++
    PointerAlignment: Left                 PointerAlignment: Right
    void* const* x = NULL;         vs.     void *const *x = NULL;
    ```

  - `SAPQ_Before` (in configuration: `Before`)
    Ensure that there is a space before pointer qualifiers.

    ```c++
    PointerAlignment: Left                 PointerAlignment: Right
    void* const* x = NULL;         vs.     void * const *x = NULL;
    ```

  - `SAPQ_After` (in configuration: `After`)
    Ensure that there is a space after pointer qualifiers.

    ```c++
    PointerAlignment: Left                 PointerAlignment: Right
    void* const * x = NULL;         vs.     void *const *x = NULL;
    ```

  - `SAPQ_Both` (in configuration: `Both`)
    Ensure that there is a space both before and after pointer qualifiers.

    ```c++
    PointerAlignment: Left                 PointerAlignment: Right
    void* const * x = NULL;         vs.     void * const *x = NULL;
    ```

**SpaceBeforeAssignmentOperators** (`Boolean`) `clang-format 3.7` `¶`

: If `false`, spaces will be removed before assignment operators.

  ```c++
  true:                                  false:
  int a = 5;                     vs.     int a= 5;
  a += 42;                               a+= 42;
  ```

**SpaceBeforeCaseColon** (`Boolean`) `clang-format 12` `¶`

: If `false`, spaces will be removed before case colon.

  ```c++
  true:                                   false
  switch (x) {                    vs.     switch (x) {
    case 1 : break;                         case 1: break;
  }                                       }
  ```

**SpaceBeforeCpp11BracedList** (`Boolean`) `clang-format 7` `¶`

: If `true`, a space will be inserted before a C++11 braced list
  used to initialize an object (after the preceding identifier or type).

  ```c++
  true:                                  false:
  Foo foo { bar };               vs.     Foo foo{ bar };
  Foo {};                                Foo{};
  vector<int> { 1, 2, 3 };               vector<int>{ 1, 2, 3 };
  new int[3] { 1, 2, 3 };                new int[3]{ 1, 2, 3 };
  ```

**SpaceBeforeCtorInitializerColon** (`Boolean`) `clang-format 7` `¶`

: If `false`, spaces will be removed before constructor initializer
  colon.

  ```c++
  true:                                  false:
  Foo::Foo() : a(a) {}                   Foo::Foo(): a(a) {}
  ```

**SpaceBeforeEnumUnderlyingTypeColon** (`Boolean`) `clang-format 23` `¶`

: If `false`, spaces will be removed before enum underlying type colon.

  ```c++
  true:                                  false:
  enum E : int {}                        enum E: int {}
  ```

**SpaceBeforeInheritanceColon** (`Boolean`) `clang-format 7` `¶`

: If `false`, spaces will be removed before inheritance colon.

  ```c++
  true:                                  false:
  class Foo : Bar {}             vs.     class Foo: Bar {}
  ```

**SpaceBeforeJsonColon** (`Boolean`) `clang-format 17` `¶`

: If `true`, a space will be added before a JSON colon. For other
  languages, e.g. JavaScript, use `SpacesInContainerLiterals` instead.

  ```c++
  true:                                  false:
  {                                      {
    "key" : "value"              vs.       "key": "value"
  }                                      }
  ```

**SpaceBeforeParens** (`SpaceBeforeParensStyle`) `clang-format 3.5` `¶`

: Defines in which cases to put a space before opening parentheses.

  Possible values:

  - `SBPO_Never` (in configuration: `Never`)
    This is **deprecated** and replaced by `Custom` below, with all
    `SpaceBeforeParensOptions` but `AfterPlacementOperator` set to
    `false`.

  - `SBPO_ControlStatements` (in configuration: `ControlStatements`)
    Put a space before opening parentheses only after control statement
    keywords (`for/if/while...`).

    ```c++
    void f() {
      if (true) {
        f();
      }
    }
    ```

  - `SBPO_ControlStatementsExceptControlMacros` (in configuration: `ControlStatementsExceptControlMacros`)
    Same as `SBPO_ControlStatements` except this option doesn't apply to
    ForEach and If macros. This is useful in projects where ForEach/If
    macros are treated as function calls instead of control statements.
    `SBPO_ControlStatementsExceptForEachMacros` remains an alias for
    backward compatibility.

    ```c++
    void f() {
      Q_FOREACH(...) {
        f();
      }
    }
    ```

  - `SBPO_NonEmptyParentheses` (in configuration: `NonEmptyParentheses`)
    Put a space before opening parentheses only if the parentheses are not
    empty.

    ```c++
    void() {
      if (true) {
        f();
        g (x, y, z);
      }
    }
    ```

  - `SBPO_Always` (in configuration: `Always`)
    Always put a space before opening parentheses, except when it's
    prohibited by the syntax rules (in function-like macro definitions) or
    when determined by other style rules (after unary operators, opening
    parentheses, etc.)

    ```c++
    void f () {
      if (true) {
        f ();
      }
    }
    ```

  - `SBPO_Custom` (in configuration: `Custom`)
    Configure each individual space before parentheses in
    `SpaceBeforeParensOptions`.

**SpaceBeforeParensOptions** (`SpaceBeforeParensCustom`) `clang-format 14` `¶`

: Control of individual space before parentheses.

  If `SpaceBeforeParens` is set to `Custom`, use this to specify
  how each individual space before parentheses case should be handled.
  Otherwise, this is ignored.

  ```yaml
  # Example of usage:
  SpaceBeforeParens: Custom
  SpaceBeforeParensOptions:
    AfterControlStatements: true
    AfterFunctionDefinitionName: true
  ```

  Nested configuration flags:

  Precise control over the spacing before parentheses.

  ```yaml
  # Should be declared this way:
  SpaceBeforeParens: Custom
  SpaceBeforeParensOptions:
    AfterControlStatements: true
    AfterFunctionDefinitionName: true
  ```

  - `bool AfterControlStatements` If `true`, put space between control statement keywords
    (for/if/while...) and opening parentheses.

    ```c++
    true:                                  false:
    if (...) {}                     vs.    if(...) {}
    ```

  - `bool AfterForeachMacros` If `true`, put space between foreach macros and opening parentheses.

    ```c++
    true:                                  false:
    FOREACH (...)                   vs.    FOREACH(...)
      <loop-body>                            <loop-body>
    ```

  - `bool AfterFunctionDeclarationName` If `true`, put a space between function declaration name and opening
    parentheses.

    ```c++
    true:                                  false:
    void f ();                      vs.    void f();
    ```

  - `bool AfterFunctionDefinitionName` If `true`, put a space between function definition name and opening
    parentheses.

    ```c++
    true:                                  false:
    void f () {}                    vs.    void f() {}
    ```

  - `bool AfterIfMacros` If `true`, put space between if macros and opening parentheses.

    ```c++
    true:                                  false:
    IF (...)                        vs.    IF(...)
      <conditional-body>                     <conditional-body>
    ```

  - `bool AfterNot` If `true`, put a space between alternative operator `not` and the
    opening parenthesis.

    ```c++
    true:                                  false:
    return not (a || b);            vs.    return not(a || b);
    ```

  - `bool AfterOverloadedOperator` If `true`, put a space between operator overloading and opening
    parentheses.

    ```c++
    true:                                  false:
    void operator++ (int a);        vs.    void operator++(int a);
    object.operator++ (10);                object.operator++(10);
    ```

  - `bool AfterPlacementOperator` If `true`, put a space between operator `new`/`delete` and opening
    parenthesis.

    ```c++
    true:                                  false:
    new (buf) T;                    vs.    new(buf) T;
    delete (buf) T;                        delete(buf) T;
    ```

  - `bool AfterRequiresInClause` If `true`, put space between requires keyword in a requires clause and
    opening parentheses, if there is one.

    ```c++
    true:                                  false:
    template<typename T>            vs.    template<typename T>
    requires (A<T> && B<T>)                requires(A<T> && B<T>)
    ...                                    ...
    ```

  - `bool AfterRequiresInExpression` If `true`, put space between requires keyword in a requires expression
    and opening parentheses.

    ```c++
    true:                                  false:
    template<typename T>            vs.    template<typename T>
    concept C = requires (T t) {           concept C = requires(T t) {
                  ...                                    ...
                }                                      }
    ```

  - `bool BeforeNonEmptyParentheses` If `true`, put a space before opening parentheses only if the
    parentheses are not empty.

    ```c++
    true:                                  false:
    void f (int a);                 vs.    void f();
    f (a);                                 f();
    ```

**SpaceBeforeRangeBasedForLoopColon** (`Boolean`) `clang-format 7` `¶`

: If `false`, spaces will be removed before range-based for loop
  colon.

  ```c++
  true:                                  false:
  for (auto v : values) {}       vs.     for(auto v: values) {}
  ```

**SpaceBeforeSquareBrackets** (`Boolean`) `clang-format 10` `¶`

: If `true`, spaces will be before  `[`.
  Lambdas will not be affected. Only the first `[` will get a space added.

  ```c++
  true:                                  false:
  int a [5];                    vs.      int a[5];
  int a [5][5];                 vs.      int a[5][5];
  ```

**SpaceInEmptyBlock** (`Boolean`) `clang-format 10` `¶`

: This option is **deprecated**. See `Block` of `SpaceInEmptyBraces`.

**SpaceInEmptyBraces** (`SpaceInEmptyBracesStyle`) `clang-format 22` `¶`

: Specifies when to insert a space in empty braces.

  This option doesn't apply to initializer braces if
  `Cpp11BracedListStyle` is not `Block`.

  Possible values:

  - `SIEB_Always` (in configuration: `Always`)
    Always insert a space in empty braces.

    ```c++
    void f() { }
    class Unit { };
    auto a = [] { };
    int x{ };
    ```

  - `SIEB_Block` (in configuration: `Block`)
    Only insert a space in empty blocks.

    ```c++
    void f() { }
    class Unit { };
    auto a = [] { };
    int x{};
    ```

  - `SIEB_Never` (in configuration: `Never`)
    Never insert a space in empty braces.

    ```c++
    void f() {}
    class Unit {};
    auto a = [] {};
    int x{};
    ```

**SpaceInEmptyParentheses** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, spaces may be inserted into `()`.
  This option is **deprecated**. See `InEmptyParentheses` of
  `SpacesInParensOptions`.

**SpacesBeforeTrailingComments** (`Unsigned`) `clang-format 3.7` `¶`

: The number of spaces before trailing line comments
  (`//` - comments).

  This does not affect trailing block comments (`/*` - comments) as those
  commonly have different usage patterns and a number of special cases.  In
  the case of Verilog, it doesn't affect a comment right after the opening
  parenthesis in the port or parameter list in a module header, because it
  is probably for the port on the following line instead of the parenthesis
  it follows.

  ```c++
  SpacesBeforeTrailingComments: 3
  void f() {
    if (true) {   // foo1
      f();        // bar
    }             // foo
  }
  ```

**SpacesInAngles** (`SpacesInAnglesStyle`) `clang-format 3.4` `¶`

: The SpacesInAnglesStyle to use for template argument lists.

  Possible values:

  - `SIAS_Never` (in configuration: `Never`)
    Remove spaces after `<` and before `>`.

    ```c++
    static_cast<int>(arg);
    std::function<void(int)> fct;
    ```

  - `SIAS_Always` (in configuration: `Always`)
    Add spaces after `<` and before `>`.

    ```c++
    static_cast< int >(arg);
    std::function< void(int) > fct;
    ```

  - `SIAS_Leave` (in configuration: `Leave`)
    Keep a single space after `<` and before `>` if any spaces were
    present. Option `Standard: Cpp03` takes precedence.

**SpacesInBlockComments** (`SpacesInBlockCommentsStyle`) `clang-format 24` `¶`

: The SpacesInBlockCommentsStyle to use for ordinary block comments.
  Documentation comments such as `/** ... */` and `/*! ... */`
  and parameter comments ending with `=` before the closing `*/` are
  left unchanged.

  Possible values:

  - `SIBCS_Never` (in configuration: `Never`)
    Remove spaces after `/*` and before `*/`.

    ```c++
    /*comment*/
    ```

  - `SIBCS_Always` (in configuration: `Always`)
    Add spaces after `/*` and before `*/`.

    ```c++
    /* comment */
    ```

  - `SIBCS_Leave` (in configuration: `Leave`)
    Leave existing spaces unchanged.

**SpacesInCStyleCastParentheses** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, spaces may be inserted into C style casts.
  This option is **deprecated**. See `InCStyleCasts` of
  `SpacesInParensOptions`.

**SpacesInConditionalStatement** (`Boolean`) `clang-format 10` `¶`

: If `true`, spaces will be inserted around if/for/switch/while
  conditions.
  This option is **deprecated**. See `InConditionalStatements` of
  `SpacesInParensOptions`.

**SpacesInContainerLiterals** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, spaces are inserted inside container literals (e.g.  ObjC and
  Javascript array and dict literals). For JSON, use
  `SpaceBeforeJsonColon` instead.

  ```js
  true:                                  false:
  var arr = [ 1, 2, 3 ];         vs.     var arr = [1, 2, 3];
  f({a : 1, b : 2, c : 3});              f({a: 1, b: 2, c: 3});
  ```

**SpacesInLineCommentPrefix** (`SpacesInLineComment`) `clang-format 13` `¶`

: How many spaces are allowed at the start of a line comment. To disable the
  maximum set it to `-1`, apart from that the maximum takes precedence
  over the minimum.

  ```c++
  Minimum = 1
  Maximum = -1
  // One space is forced

  //  but more spaces are possible

  Minimum = 0
  Maximum = 0
  //Forces to start every comment directly after the slashes
  ```

  Note that in line comment sections the relative indent of the subsequent
  lines is kept, that means the following:

  ```c++
  before:                                   after:
  Minimum: 1
  //if (b) {                                // if (b) {
  //  return true;                          //   return true;
  //}                                       // }

  Maximum: 0
  /// List:                                 ///List:
  ///  - Foo                                /// - Foo
  ///    - Bar                              ///   - Bar
  ```

  This option has only effect if `ReflowComments` is set to `true`.

  Nested configuration flags:

  Control of spaces within a single line comment.

  - `unsigned Minimum` The minimum number of spaces at the start of the comment.

  - `unsigned Maximum` The maximum number of spaces at the start of the comment.

**SpacesInParens** (`SpacesInParensStyle`) `clang-format 17` `¶`

: Defines in which cases spaces will be inserted after `(` and before
  `)`.

  Possible values:

  - `SIPO_Never` (in configuration: `Never`)
    Never put a space in parentheses.

    ```c++
    void f() {
      if(true) {
        f();
      }
    }
    ```

  - `SIPO_Custom` (in configuration: `Custom`)
    Configure each individual space in parentheses in
    `SpacesInParensOptions`.

**SpacesInParensOptions** (`SpacesInParensCustom`) `clang-format 17` `¶`

: Control of individual spaces in parentheses.

  If `SpacesInParens` is set to `Custom`, use this to specify
  how each individual space in parentheses case should be handled.
  Otherwise, this is ignored.

  ```yaml
  # Example of usage:
  SpacesInParens: Custom
  SpacesInParensOptions:
    ExceptDoubleParentheses: false
    InConditionalStatements: true
    InEmptyParentheses: true
  ```

  Nested configuration flags:

  Precise control over the spacing in parentheses.

  ```yaml
  # Should be declared this way:
  SpacesInParens: Custom
  SpacesInParensOptions:
    ExceptDoubleParentheses: false
    InConditionalStatements: true
    Other: true
  ```

  - `bool ExceptDoubleParentheses` Override any of the following options to prevent addition of space
    when both opening and closing parentheses use multiple parentheses.

    ```c++
    true:
    __attribute__(( noreturn ))
    __decltype__(( x ))
    if (( a = b ))
     false:
       Uses the applicable option.
    ```

  - `bool InConditionalStatements` Put a space in parentheses only inside conditional statements
    (`for/if/while/switch...`).

    ```c++
    true:                                  false:
    if ( a )  { ... }              vs.     if (a) { ... }
    while ( i < 5 )  { ... }               while (i < 5) { ... }
    ```

  - `bool InCStyleCasts` Put a space in C style casts.

    ```c++
    true:                                  false:
    x = ( int32 )y                  vs.    x = (int32)y
    y = (( int (*)(int) )foo)(x);          y = ((int (*)(int))foo)(x);
    ```

  - `bool InEmptyParentheses` Insert a space in empty parentheses, i.e. `()`.

    ```c++
    true:                                false:
    void f( ) {                    vs.   void f() {
      int x[] = {foo( ), bar( )};          int x[] = {foo(), bar()};
      if (true) {                          if (true) {
        f( );                                f();
      }                                    }
    }                                    }
    ```

  - `bool Other` Put a space in parentheses not covered by preceding options.

    ```c++
    true:                                 false:
    t f( Deleted & ) & = delete;    vs.   t f(Deleted &) & = delete;
    ```

**SpacesInParentheses** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, spaces will be inserted after `(` and before `)`.
  This option is **deprecated**. The previous behavior is preserved by using
  `SpacesInParens` with `Custom` and by setting all
  `SpacesInParensOptions` to `true` except for `InCStyleCasts` and
  `InEmptyParentheses`.

**SpacesInSquareBrackets** (`Boolean`) `clang-format 3.7` `¶`

: If `true`, spaces will be inserted after `[` and before `]`.
  Lambdas without arguments or unspecified size array declarations will not
  be affected.

  ```c++
  true:                                  false:
  int a[ 5 ];                    vs.     int a[5];
  std::unique_ptr<int[]> foo() {} // Won't be affected
  ```

**Standard** (`LanguageStandard`) `clang-format 3.7` `¶`

: Parse and format C++ constructs compatible with this standard.

  ```c++
  c++03:                                 latest:
  vector<set<int> > x;           vs.     vector<set<int>> x;
  ```

  Possible values:

  - `LS_Cpp03` (in configuration: `c++03`)
    Parse and format as C++03.
    `Cpp03` is a deprecated alias for `c++03`

  - `LS_Cpp11` (in configuration: `c++11`)
    Parse and format as C++11.

  - `LS_Cpp14` (in configuration: `c++14`)
    Parse and format as C++14.

  - `LS_Cpp17` (in configuration: `c++17`)
    Parse and format as C++17.

  - `LS_Cpp20` (in configuration: `c++20`)
    Parse and format as C++20.

  - `LS_Cpp23` (in configuration: `c++23`)
    Parse and format as C++23.

  - `LS_Cpp26` (in configuration: `c++26`)
    Parse and format as C++26.

  - `LS_Latest` (in configuration: `Latest`)
    Parse and format using the latest supported language version.
    `Cpp11` is a deprecated alias for `Latest`

  - `LS_Auto` (in configuration: `Auto`)
    Automatic detection based on the input.

**StatementAttributeLikeMacros** (`List of Strings`) `clang-format 12` `¶`

: Macros which are ignored in front of a statement, as if they were an
  attribute. So that they are not parsed as identifier, for example for Qts
  emit.

  ```c++
  AlignConsecutiveDeclarations: true
  StatementAttributeLikeMacros: []
  unsigned char data = 'x';
  emit          signal(data); // This is parsed as variable declaration.

  AlignConsecutiveDeclarations: true
  StatementAttributeLikeMacros: [emit]
  unsigned char data = 'x';
  emit signal(data); // Now it's fine again.
  ```

**StatementMacros** (`List of Strings`) `clang-format 8` `¶`

: A vector of macros that should be interpreted as complete statements.

  Typical macros are expressions and require a semicolon to be added.
  Sometimes this is not the case, and this allows to make clang-format aware
  of such cases.

  For example: Q_UNUSED

**TabWidth** (`Unsigned`) `clang-format 3.7` `¶`

: The number of columns used for tab stops.

**TableGenBreakInsideDAGArg** (`DAGArgStyle`) `clang-format 19` `¶`

: The styles of the line break inside the DAGArg in TableGen.

  Possible values:

  - `DAS_DontBreak` (in configuration: `DontBreak`)
    Never break inside DAGArg.

    ```c++
    let DAGArgIns = (ins i32:$src1, i32:$src2);
    ```

  - `DAS_BreakElements` (in configuration: `BreakElements`)
    Break inside DAGArg after each list element but for the last.
    This aligns to the first element.

    ```c++
    let DAGArgIns = (ins i32:$src1,
                         i32:$src2);
    ```

  - `DAS_BreakAll` (in configuration: `BreakAll`)
    Break inside DAGArg after the operator and the all elements.

    ```c++
    let DAGArgIns = (ins
        i32:$src1,
        i32:$src2
    );
    ```

**TableGenBreakingDAGArgOperators** (`List of Strings`) `clang-format 19` `¶`

: Works only when TableGenBreakInsideDAGArg is not DontBreak.
  The string list needs to consist of identifiers in TableGen.
  If any identifier is specified, this limits the line breaks by
  TableGenBreakInsideDAGArg option only on DAGArg values beginning with
  the specified identifiers.

  For example the configuration,

  ```yaml
  TableGenBreakInsideDAGArg: BreakAll
  TableGenBreakingDAGArgOperators: [ins, outs]
  ```

  makes the line break only occurs inside DAGArgs beginning with the
  specified identifiers `ins` and `outs`.

  ```c++
  let DAGArgIns = (ins
      i32:$src1,
      i32:$src2
  );
  let DAGArgOtherID = (other i32:$other1, i32:$other2);
  let DAGArgBang = (!cast<SomeType>("Some") i32:$src1, i32:$src2)
  ```

**TemplateNames** (`List of Strings`) `clang-format 20` `¶`

: A vector of non-keyword identifiers that should be interpreted as template
  names.

  A `<` after a template name is annotated as a template opener instead of
  a binary operator.

**TypeNames** (`List of Strings`) `clang-format 17` `¶`

: A vector of non-keyword identifiers that should be interpreted as type
  names.

  A `*`, `&`, or `&&` between a type name and another non-keyword
  identifier is annotated as a pointer or reference token instead of a
  binary operator.

**TypenameMacros** (`List of Strings`) `clang-format 9` `¶`

: A vector of macros that should be interpreted as type declarations instead
  of as function calls.

  These are expected to be macros of the form:

  ```c++
  STACK_OF(...)
  ```

  In the .clang-format configuration file, this can be configured like:

  ```yaml
  TypenameMacros: [STACK_OF, LIST]
  ```

  For example: OpenSSL STACK_OF, BSD LIST_ENTRY.

**UseCRLF** (`Boolean`) `clang-format 10` `¶`

: This option is **deprecated**. See `LF` and `CRLF` of `LineEnding`.

**UseTab** (`UseTabStyle`) `clang-format 3.7` `¶`

: The way to use tab characters in the resulting file.

  Possible values:

  - `UT_Never` (in configuration: `Never`)
    Never use tab.

  - `UT_ForIndentation` (in configuration: `ForIndentation`)
    Use tabs only for indentation.

  - `UT_ForContinuationAndIndentation` (in configuration: `ForContinuationAndIndentation`)
    Fill all leading whitespace with tabs, and use spaces for alignment that
    appears within a line (e.g. consecutive assignments and declarations).

  - `UT_AlignWithSpaces` (in configuration: `AlignWithSpaces`)
    Use tabs for line continuation and indentation, and spaces for
    alignment.

  - `UT_Always` (in configuration: `Always`)
    Use tabs whenever we need to fill whitespace that spans at least from
    one tab stop to the next one.

**VariableTemplates** (`List of Strings`) `clang-format 20` `¶`

: A vector of non-keyword identifiers that should be interpreted as variable
  template names.

  A `)` after a variable template instantiation is **not** annotated as
  the closing parenthesis of C-style cast operator.

**VerilogBreakBetweenInstancePorts** (`Boolean`) `clang-format 17` `¶`

: For Verilog, put each port on its own line in module instantiations.

  ```c++
  true:
  ffnand ff1(.q(),
             .qbar(out1),
             .clear(in1),
             .preset(in2));

  false:
  ffnand ff1(.q(), .qbar(out1), .clear(in1), .preset(in2));
  ```

**WhitespaceSensitiveMacros** (`List of Strings`) `clang-format 11` `¶`

: A vector of macros which are whitespace-sensitive and should not
  be touched.

  These are expected to be macros of the form:

  ```c++
  STRINGIZE(...)
  ```

  In the .clang-format configuration file, this can be configured like:

  ```yaml
  WhitespaceSensitiveMacros: [STRINGIZE, PP_STRINGIZE]
  ```

  For example: BOOST_PP_STRINGIZE

**WrapNamespaceBodyWithEmptyLines** (`WrapNamespaceBodyWithEmptyLinesStyle`) `clang-format 20` `¶`

: Wrap namespace body with empty lines.

  Possible values:

  - `WNBWELS_Never` (in configuration: `Never`)
    Remove all empty lines at the beginning and the end of namespace body.

    ```c++
    namespace N1 {
    namespace N2 {
    function();
    }
    }
    ```

  - `WNBWELS_Always` (in configuration: `Always`)
    Always have at least one empty line at the beginning and the end of
    namespace body except that the number of empty lines between consecutive
    nested namespace definitions is not increased.

    ```c++
    namespace N1 {
    namespace N2 {

    function();

    }
    }
    ```

  - `WNBWELS_Leave` (in configuration: `Leave`)
    Keep existing newlines at the beginning and the end of namespace body.
    `MaxEmptyLinesToKeep` still applies.

% END_FORMAT_STYLE_OPTIONS

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangFormatStyleOptions.html. Licence: Apache-2.0 with LLVM exceptions.
