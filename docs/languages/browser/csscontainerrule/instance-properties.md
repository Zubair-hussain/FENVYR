# CSSContainerRule: Instance properties

_Inherits properties from its ancestors `CSSConditionRule`, `CSSGroupingRule`, and `CSSRule`._

- `CSSContainerRule.conditions` (read-only)
  - : Returns an array of objects, each of which specifies a container condition in a `@container` rule.
    The objects have a `name` string property and a `query` string property, either of which may be the empty string if not defined.
    The `name` represents the name of a container, and the `query` represents the set of feature tests that must be true for the particular condition to apply.
- `CSSContainerRule.containerName` (read-only)
  - : Returns a string representing the name of the container condition of a `@container`, when there is just one condition.
    If there are multiple container conditions, or if there is just one condition that does not specify a name, this is the empty string.
- `CSSContainerRule.containerQuery` (read-only)
  - : Returns a string representing the container query for the container condition of a `@container`, when there is only one condition.
    This represents a set of feature tests that must all be true for the condition to apply.
    If there are multiple container conditions, or if there is just one condition that does not specify a query, this is the empty string.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSContainerRule. Licence: CC BY-SA 2.5, code examples CC0.
