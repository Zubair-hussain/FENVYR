# Quantifier: *, +, ?, {n}, {n,}, {n,m}: Syntax

```regex
// Greedy
atom?
atom*
atom+
atom{count}
atom{min,}
atom{min,max}

// Non-greedy
atom??
atom*?
atom+?
atom{count}?
atom{min,}?
atom{min,max}?
```

> [!NOTE]
> Adding `?` after `{count}` is syntactically valid but practically useless. Since `{count}` always matches exactly `count` times, `atom{count}?` behaves the same as `atom{count}`.

### Parameters

- `atom`
  - : A single [atom](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Regular_expressions#atoms).
- `count`
  - : A non-negative integer. The number of times the atom should be repeated.
- `min`
  - : A non-negative integer. The minimum number of times the atom can be repeated.
- `max` (optional)
  - : A non-negative integer. The maximum number of times the atom can be repeated. If omitted, the atom can be repeated as many times as needed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Regular_expressions/Quantifier. Licence: CC BY-SA 2.5, code examples CC0.
