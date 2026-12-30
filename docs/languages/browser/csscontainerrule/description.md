# CSSContainerRule: Description

A `CSSContainerRule` object represents a `@container` rule.

A `@container` rule defines one or more comma-separated _container conditions_.
Each container condition consists of a "name" and/or a "query", where the "name" indicates the name of the container to which the condition applies and the "query" specifies one or more logically combined feature checks on a container's properties.
If any of the container conditions match a container, the indicated styles are applied.

> [!NOTE]
> Support for multiple container conditions is indicated by the `conditions` key in the [Browser compatibility](#browser_compatibility) table (earlier versions of the specification allowed only a single container condition).
> This affects how `CSSContainerRule` and `@container` are used.

A contrived example consisting of three conditions is shown below.
This will match a container named `main-content` if its width is between `600px` and `800px`, any container that has a height greater than `800px`, or any container named `other-content`.

```css
@container main-content (width > 600px) and (width < 800px), (height > 800px), other-content {
  /* Apply styles */
}
```

In supporting browsers, the `CSSContainerRule.conditions` property represents a `@container` as an array of objects, each of which defines a single container condition.
The objects have the properties `name` and `query`, which may be the empty string (`""`).
The `conditions` property for the `@container` example above would look like this:

```js
[
  { name: "main-content", query: "(width > 600px) and (width < 800px)" },
  { name: "", query: "(height > 800px)" },
  { name: "other-content", query: "" },
];
```

The `containerName` and `containerQuery` properties predate support for container rules with multiple container conditions.
For a container rule with a _single container condition_ they contain the name and query of that condition (mirroring the `name` and `query` properties of the object in the `conditions` array).
For a container rule with multiple conditions they are both set to the empty string.

Note that browsers that don't support the `conditions` property only allow container rules with a single container condition.
An `@container` with multiple container conditions will not be parsed, and no corresponding `CSSContainerRule` will be created.

You can also get the text for the whole condition using `CSSConditionRule.conditionText`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSContainerRule. Licence: CC BY-SA 2.5, code examples CC0.
