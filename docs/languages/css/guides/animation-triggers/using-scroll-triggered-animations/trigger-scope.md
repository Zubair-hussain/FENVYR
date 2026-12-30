# Using CSS scroll-triggered animations: Trigger scope

If multiple triggers use the same `timeline-trigger-name`, because of how [triggers are determined by the browser](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/trigger-scope#description) by default, the triggers will be associated with the last element in the HTML source order that has that `timeline-trigger-name` value. This is likely not the desired behavior.

For example, if a document contains multiple repeated components, each containing a scroll-triggered animation where the animated element and tracked element are different elements, all of the animated elements will have their animations controlled by the last component's trigger, unless you use a different `timeline-trigger-name` in each component, or scope the name by subtree.

The `trigger-scope` property limits the visibility, or "scope", of a `timeline-trigger-name` value to a specific subtree. The result is that each animated element can only have its animation triggered by a trigger created within the same scoped subtree. See the `trigger-scope` reference page for details of how this works and a [`trigger-scope` example](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/trigger-scope#examples).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Animation_triggers/Using_scroll-triggered_animations. Licence: CC BY-SA 2.5, code examples CC0.
