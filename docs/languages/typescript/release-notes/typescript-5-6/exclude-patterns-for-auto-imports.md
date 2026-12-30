# Disallowed Nullish and Truthy Checks: Exclude Patterns for Auto-Imports

TypeScript's language service now allows you to specify a list of regular expression patterns which will filter away auto-import suggestions from certain specifiers.
For example, if you want to exclude all "deep" imports from a package like `lodash`, you could configure the following preference in Visual Studio Code:

```json5
{
    "typescript.preferences.autoImportSpecifierExcludeRegexes": [
        "^lodash/.*$"
    ]
}
```

Or going the other way, you might want to disallow importing from the entry-point of a package:

```json5
{
    "typescript.preferences.autoImportSpecifierExcludeRegexes": [
        "^lodash$"
    ]
}
```

One could even avoid `node:` imports by using the following setting:

```json5
{
    "typescript.preferences.autoImportSpecifierExcludeRegexes": [
        "^node:"
    ]
}
```

Note that if you want to specify certain flags like `i` or `u`, you will need to surround your regular expression with slashes.
When providing surrounding slashes, you'll need to escape other inner slashes.

```json5
{
    "typescript.preferences.autoImportSpecifierExcludeRegexes": [
        "^./lib/internal",        // no escaping needed
        "/^.\\/lib\\/internal/",  // escaping needed - note the leading and trailing slashes
        "/^.\\/lib\\/internal/i"  // escaping needed - we needed slashes to provide the 'i' regex flag
    ]
}
```

In Visual Studio Code, the same settings can be applied for JavaScript through `javascript.preferences.autoImportSpecifierExcludeRegexes`.

For more information, [see the implementation here](https://github.com/microsoft/TypeScript/pull/59543).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
