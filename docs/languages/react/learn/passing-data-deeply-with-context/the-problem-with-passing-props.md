# Passing Data Deeply with Context: The problem with passing props

[Passing props](/learn/passing-props-to-a-component) is a great way to explicitly pipe data through your UI tree to the components that use it.

But passing props can become verbose and inconvenient when you need to pass some prop deeply through the tree, or if many components need the same prop. The nearest common ancestor could be far removed from the components that need data, and [lifting state up](/learn/sharing-state-between-components) that high can lead to a situation called "prop drilling".

Lifting state up

Prop drilling

Wouldn't it be great if there were a way to "teleport" data to the components in the tree that need it without passing props? With React's context feature, there is!

---
Source: React documentation by Meta, https://react.dev/learn/passing-data-deeply-with-context. Licence: CC BY 4.0.
