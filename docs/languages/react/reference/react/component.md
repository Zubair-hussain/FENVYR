# Component

We recommend defining components as functions instead of classes. [See how to migrate.](#alternatives)

`Component` is the base class for the React components defined as [JavaScript classes.](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes) Class components are still supported by React, but we don't recommend using them in new code.

```js
class Greeting extends Component {
  render() {
    return <h1>Hello, {this.props.name}!</h1>;
  }
}
```

---

---
Source: React documentation by Meta, https://react.dev/reference/react/Component. Licence: CC BY 4.0.
