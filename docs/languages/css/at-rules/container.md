# `@container` CSS at-rule

The **`@container`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules) is a conditional group rule that applies styles to a [containment context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#naming_containment_contexts).
Style declarations are filtered by a condition and applied to the elements within the container if the condition is true.
The condition is evaluated when the queried container size, [`<style-feature>`](#container_style_queries), or scroll-state changes.

The condition must specify a `container-name`, a `<container-query>`, or both.

The `container-name` property specifies a list of query container names, which are used to filter which containers are targeted by the `@container` rules. If only a `container-name` value is included (a [name-only container query](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#name-only_container_queries)), the contained rules are applied to any containers with one or more of those `container-name` values set on them.

The container features in the `<container-query>` are evaluated against the selected containers.
If no `<container-name>` is specified, the `<container-query>` features are evaluated against the nearest ancestor query container that has the matching [`container-type`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/container-type).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@container. Licence: CC BY-SA 2.5, code examples CC0.
