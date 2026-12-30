# Using CSS transitions: Which CSS properties can be transitioned?

The Web author can define which property has to be animated and in which way. This allows the creation of complex transitions. However, some properties are [not animatable](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Animatable_properties) as it doesn't make sense to animate them.

> [!NOTE]
> The `auto` value is often a very complex case. The specification recommends not animating from and to `auto`. Some user agents, like those based on Gecko, implement this requirement and others, like those based on WebKit, are less strict. Using animations with `auto` may lead to unpredictable results, depending on the browser and its version, and should be avoided.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Transitions/Using. Licence: CC BY-SA 2.5, code examples CC0.
