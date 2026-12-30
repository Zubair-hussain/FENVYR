# Magic comments

**Magic comments** (also called **comment directives**, **annotations**, etc.) are special types of [comments](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#comments) that are recognized by certain engines, bundlers, type checkers, debuggers, etc. (collectively referred to as _consumers_) to enable opt-in functionality. Because they're comments, consumers that don't understand them ignore them. This article introduces the various types of magic comments commonly seen in JavaScript source code and their intended consumers.

Usually, the presence or absence of magic comments doesn't change the program's runtime behavior—for example, they may optimize execution, enable/disable static checking, or provide additional metadata. This contrasts with _directives_, which are strings that do alter runtime behavior. Examples include the standard [`"use strict"`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Strict_mode) directive to opt into strict mode and React's [`"use server"`](https://react.dev/reference/rsc/use-server) and [`"use client"`](https://react.dev/reference/rsc/use-client) directives that determine if a component is executed server-side or client-side.

To avoid collision with regular comments, magic comments are usually marked by _sigils_, such as a leading `#` or `@` character: `//# my-setting-name` or `//@ my-setting-name`. The exact syntax varies between comment types.

> [!NOTE]
> There's no universal name for this type of feature, and the "alternatives" we listed may have subtle differences: _pragmas_ are usually placed at the beginning of the file and inform compilers or engines about the entire script; _annotations_ may be placed anywhere and apply to a specific construct; _directives_ are generic terms but may be ambiguous with the JavaScript `"use strict"` style convention. In our writing, we use all these words interchangeably.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Magic_comments. Licence: CC BY-SA 2.5, code examples CC0.
