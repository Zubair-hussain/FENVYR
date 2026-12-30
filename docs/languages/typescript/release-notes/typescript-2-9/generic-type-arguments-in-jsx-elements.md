# Support `number` and `symbol` named properties with `keyof` and mapped types: Generic type arguments in JSX elements

JSX elements now allow passing type arguments to generic components.

##### Example

```ts
class GenericComponent<P> extends React.Component<P> {
  internalProp: P;
}

type Props = { a: number; b: string };

const x = <GenericComponent<Props> a={10} b="hi" />; // OK

const y = <GenericComponent<Props> a={10} b={20} />; // Error
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.9.html. Licence: CC BY 4.0, code MIT.
