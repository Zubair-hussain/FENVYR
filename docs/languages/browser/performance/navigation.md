# Performance: navigation property

The legacy
**`Performance.navigation`**
read-only property returns a `PerformanceNavigation` object representing
the type of navigation that occurs in the given browsing context, such as the number of
redirections needed to fetch the resource.

This property is not available in workers.

> [!WARNING]
> This property is deprecated in the [Navigation Timing Level 2 specification](https://w3c.github.io/navigation-timing/#obsolete). Please use the
> `PerformanceNavigationTiming` interface instead.

## Value

A `PerformanceNavigation` object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Performance/navigation. Licence: CC BY-SA 2.5, code examples CC0.
