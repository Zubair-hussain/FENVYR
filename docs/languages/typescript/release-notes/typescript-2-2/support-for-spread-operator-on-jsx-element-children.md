# Support for Mix-in classes: Support for spread operator on JSX element children

TypeScript 2.2 adds support for using spread on JSX element children.
Please see [facebook/jsx#57](https://github.com/facebook/jsx/issues/57) for more details.

##### Example

```ts
function Todo(prop: { key: number; todo: string }) {
  return <div>{prop.key.toString() + prop.todo}</div>;
}

function TodoList({ todos }: TodoListProps) {
  return (
    <div>{...todos.map(todo => <Todo key={todo.id} todo={todo.todo} />)}</div>
  );
}

let x: TodoListProps;

<TodoList {...x} />;
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.2.html. Licence: CC BY 4.0, code MIT.
