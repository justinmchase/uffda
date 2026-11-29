---
id: standard-library-004
title: brand attaches a symbol without changing the raw value
spec_ref: ".agents/specifications/standard-library.spec.md#default-global-surface; .agents/specifications/runtime/brands.spec.md#attaching-a-brand; .agents/specifications/runtime/brands.spec.md#propagation"
---

# brand attaches a symbol

## Requirement

Preconditions:

- The runtime has its default global environment.

Expected behavior:

- `brand` MUST be a default global with declared arity two and parameters
  `value` and `symbol`.
- `(brand value symbol)` MUST return `value` with that global registry symbol
  attached. The result MUST have the same runtime type and MUST compare equal
  to `value` under strict equality.
- The call MUST succeed for a string and for a number. Brands MUST NOT be
  object properties.
- A symbol the value already carries MUST leave that value unchanged. Attaching
  a second symbol MUST keep the first.
- `(id branded)` MUST still carry the brand.
- `(add)` of a branded number and `(join)` of a branded string MUST return a
  new value that carries no brands.
- A call that does not pass exactly two arguments, or whose second argument is
  not a symbol, MUST fail.

Postconditions:

- Tests: `src/globals/tests.rs`.
