# URL Pattern API: Concepts and usage

Patterns are specified using the `URLPattern` interface.
The pattern syntax is based on the syntax from the [path-to-regexp](https://github.com/pillarjs/path-to-regexp) library.
Patterns can contain:

- Literal strings which will be matched exactly.
- Wildcards (`/posts/*`) that match any character.
- Named groups (`/books/:id`) which extract a part of the matched URL.
- Non-capturing groups (`/books{/old}?`) which make parts of a pattern optional or be matched multiple times.
- `RegExp` groups (`/books/(\\d+)`) which make arbitrarily complex regex matches.
  _Note that the parentheses are not part of the regex but instead define their contents as a regex._
  Some APIs prohibit the use of regular expression groups in `URLPattern` objects.
  The `hasRegExpGroups` property indicates whether or not regular expression groups are used.

You can find details about the syntax in the [pattern syntax](#pattern_syntax) section below.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URL_Pattern_API. Licence: CC BY-SA 2.5, code examples CC0.
