# no unnecessary type annotations: Examples

### Variables

```ts
class Counter {
  count = 0;
}

declare function getUserName(): string;

let counter: Counter = new Counter();
const userName: string = getUserName();
```

```ts
class Counter {
  count = 0;
}

declare function getUserName(): string;
declare function create<T = number>(): T;

let counter = new Counter();
const userName = getUserName();

// Without the annotation, the type would be just `Counter`
let possibleCounter: Counter | undefined = new Counter();

// Without the annotation, the type would be `0`
const count: number = 0;

// Without the annotation, `create` would return its default, `number`
const created: string = create();
```

### Function Parameters

```ts
interface User {
  name: string;
}

declare const users: User[];

// `forEach` already tells TypeScript that `user` is a `User`
users.forEach((user: User) => {
  console.log(user.name);
});

type Greet = (user: User) => string;

// `Greet` already tells TypeScript that `user` is a `User`
const greet: Greet = (user: User) => `Hello, ${user.name}!`;

declare const defaults: { limit: number };

// `defaults.limit` already tells TypeScript that `limit` is a `number`
function fetchUsers(limit: number = defaults.limit) {}
```

```ts
interface User {
  name: string;
}

declare const users: User[];

users.forEach(user => {
  console.log(user.name);
});

type Greet = (user: User) => string;

const greet: Greet = user => `Hello, ${user.name}!`;

declare const defaults: { limit: number };

function fetchUsers(limit = defaults.limit) {}

// Without the annotation, the type would be just `number`
function parseLimit(limit: number | string = defaults.limit) {}

// Nothing else says what `user` is, so the annotation is needed
const getLength = (user: User) => user.name.length;
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-type-annotations. Licence: MIT.
