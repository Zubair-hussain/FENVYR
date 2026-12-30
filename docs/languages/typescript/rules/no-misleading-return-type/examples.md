# no misleading return type: Examples

```ts
function getStatus(): string | null {
  return 'ready';
}

async function getAsyncStatus(): Promise<string | null> {
  return 'ready';
}

function getStatuses(): (string | null)[] {
  return ['ready'];
}

function getUser(): { readonly name: string | null } {
  return { name: 'user' };
}
```

```ts
function getStatus(): string {
  return 'ready';
}

async function getAsyncStatus(): Promise<string> {
  return 'ready';
}

function getStatuses(): string[] {
  return ['ready'];
}

function getUser(): { readonly name: string } {
  return { name: 'user' };
}
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-misleading-return-type. Licence: MIT.
