# Using CSS counters

**CSS counters** let you adjust the appearance of content based on its location in a document.
For example, you can use counters to automatically number the headings on a webpage or to change the numbering on ordered lists.

Counters are, in essence, variables maintained by CSS whose values may be incremented or decremented by CSS rules that track how many times they're used. The following things affect the counter values on an element:

1. Counters are [inherited](#counter_inheritance_and_propagation) from the parent element or received from a previous sibling.
2. New counters are instantiated using `counter-reset` property.
3. Counters are incremented using `counter-increment` property.
4. Counters are directly set to a value using the `counter-set` property.

You can define your own named counters, and you can also manipulate the `list-item` counter that is created by default for all ordered lists.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Counter_styles/Using_counters. Licence: CC BY-SA 2.5, code examples CC0.
