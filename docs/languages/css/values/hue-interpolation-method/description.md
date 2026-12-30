# `<hue-interpolation-method>` CSS type: Description

The `<hue-interpolation-method>` data type specifies the algorithm used for interpolation between `hue` values. The interpolation method specifies how to find a midpoint between two hue values based on a color wheel.
It is used as a component of the `&lt;color-interpolation-method&gt;` data type.

A `<hue-interpolation-method>` value consists of the name of a hue interpolation algorithm, either `longer`, `shorter`, `increase` or `decrease` followed by a literal token `hue`. When interpolating `<hue>` values, the hue interpolation algorithm defaults to [`shorter`](#shorter).

### Hue algorithms

Any pair of hue angles correspond to two radii on the color wheel, which cut the circumference into two possible arcs for interpolation. Both arcs start at the first radius and end at the second radius, but one goes clockwise and the other goes counterclockwise.

For a pair of hue angles `θ1` and `θ2` normalized to the range `[0deg, 360deg)`, there are four algorithms to determine which arc is used when interpolating from `θ1` to `θ2`.

> [!NOTE]
> The following descriptions and illustrations are based on color wheels in which hue angles increase in a clockwise direction. Be aware that there are color wheels where an increase in angles will be a counterclockwise operation.

#### Shorter hue

When `shorter hue` is specified or defaulted, the shorter arc is used. In this case, when the two radii coincide, the arc degenerates to a single point. When both arcs have the same length:

- If `θ1 < θ2`, use the clockwise arc.

- If `θ1 > θ2`, use the counterclockwise arc.

| `θ1 = 45deg`, `θ2 = 135deg`                                        | `θ1 = 135deg`, `θ2 = 45deg`                                        |
| ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| ![shorter with θ1 = 45deg and θ2 = 135deg](shorter_increasing.png) | ![shorter with θ1 = 135deg and θ2 = 45deg](shorter_decreasing.png) |

#### Longer hue

When `longer hue` is specified, the longer arc is used. In this case, when the two radii coincide:

- If `θ1 > θ2`, the arc becomes the full circumference with a counterclockwise orientation.

When both arcs have the same length:

- If `θ1 < θ2`, use the clockwise arc.
- If `θ1 > θ2`, use the counterclockwise arc.

| `θ1 = 45deg`, `θ2 = 135deg`                                      | `θ1 = 135deg`, `θ2 = 45deg`                                      |
| ---------------------------------------------------------------- | ---------------------------------------------------------------- |
| ![longer with θ1 = 45deg and θ2 = 135deg](longer_decreasing.png) | ![longer with θ1 = 135deg and θ2 = 45deg](longer_increasing.png) |

#### Increasing hue

When `increasing hue` is specified, the clockwise arc is used. In this case, when the two radii coincide, the arc degenerates to a single point.

| `θ1 = 45deg`, `θ2 = 135deg`                                           | `θ1 = 135deg`, `θ2 = 45deg`                                          |
| --------------------------------------------------------------------- | -------------------------------------------------------------------- |
| ![increasing with θ1 = 45deg and θ2 = 135deg](shorter_increasing.png) | ![increasing with θ1 = 135deg and θ2 = 45deg](longer_increasing.png) |

#### Decreasing hue

When `decreasing hue` is specified, the counterclockwise arc is used. In this case, when the two radii coincide, the arc degenerates to a single point.

| `θ1 = 45deg`, `θ2 = 135deg`                                          | `θ1 = 135deg`, `θ2 = 45deg`                                           |
| -------------------------------------------------------------------- | --------------------------------------------------------------------- |
| ![decreasing with θ1 = 45deg and θ2 = 135deg](longer_decreasing.png) | ![decreasing with θ1 = 135deg and θ2 = 45deg](shorter_decreasing.png) |

### Pairwise equivalent

As there are only two arcs to choose from, these algorithms are pairwise equivalent under certain circumstances. Specifically:

- If `0deg < θ2 - θ1 < 180deg` or `θ2 - θ1 < -180deg`, `shorter` and `increasing` are equivalent, whereas `longer` and `decreasing` are equivalent.
- If `-180deg < θ2 - θ1 < 0deg` or `θ2 - θ1 > 180deg`, `shorter` and `decreasing` are equivalent, whereas `longer` and `increasing` are equivalent.

A notable feature of `increasing` and `decreasing` is that when the hue angle difference passes through `180deg` during transition or animation, the arc will not flip to the other side like `shorter` and `longer` do.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/hue-interpolation-method. Licence: CC BY-SA 2.5, code examples CC0.
