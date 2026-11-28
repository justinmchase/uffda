---
id: brand-001
title: Brand matches one item that already carries the symbol
spec_ref: ".agents/specifications/patterns/runtime/brand.spec.md#behavioral-expectations; .agents/specifications/patterns/runtime/brand.spec.md#input-consumption; .agents/specifications/patterns/runtime/brand.spec.md#expected-output"
---

# Brand pattern

## Requirement

Preconditions:

- A brand pattern names a symbol and is evaluated at an input position.

Expected behavior:

- `@Id` MUST succeed and consume one item when that item carries `@Id`,
  including a string whose text is not an identifier and a number.
- The success value MUST be that same item, still carrying the brand.
- `@Id` MUST fail without consumption when the item has no such brand, and at
  end of input.
- `@Id` MUST NOT parse or validate the item's text, and MUST NOT attach a brand.
- `string & @Id` MUST succeed only for a string that carries `@Id`.

Postconditions:

- Tests: `src/pattern/tests.rs`.
