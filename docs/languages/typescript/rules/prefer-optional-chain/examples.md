# prefer optional chain: Examples

```ts
foo && foo.a && foo.a.b && foo.a.b.c;
foo && foo['a'] && foo['a'].b && foo['a'].b.c;
foo && foo.a && foo.a.b && foo.a.b.method && foo.a.b.method();

// With empty objects
(((foo || {}).a || {}).b || {}).c;
(((foo || {})['a'] || {}).b || {}).c;

// With negated `or`s
!foo || !foo.bar;
!foo || !foo[bar];
!foo || !foo.bar || !foo.bar.baz || !foo.bar.baz();

// this rule also supports converting chained strict nullish checks:
foo.a !== null && foo.a !== undefined && foo.a.b;

// With ternaries
foo == null ? undefined : foo.bar;
foo != null ? foo.bar : undefined;
```

```ts
foo?.a?.b?.c;
foo?.['a']?.b?.c;
foo?.a?.b?.method?.();

foo?.a?.b?.c?.d?.e;

!foo?.bar;
!foo?.[bar];
!foo?.bar?.baz?.();

foo?.a != null;

foo?.bar;
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/prefer-optional-chain. Licence: MIT.
