# Using CSS typed arithmetic: CSS typed arithmetic rules

When performing calculations on values in CSS, there are some rules around compatibility of values with different data types.

### Addition and subtraction

When adding or subtracting values, all the values must be within the same overall data type. The following examples all produce valid results:

```css
/* <length-percentage> units */
calc(250px - 150px)
calc(100% - 50px)
calc(50vw + 2rem)
calc(25cqw + 3in)

/* <angle> units */
calc(40deg + 2rad)
calc(420deg - 1turn)
```

However, the following are invalid. The results of such mixed-type calculations would be meaningless:

```css
calc(200px + 100ms)
calc(50% + 90deg)
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic. Licence: CC BY-SA 2.5, code examples CC0.
