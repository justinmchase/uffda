---
id: brand-001
title: Brand matches the symbol or a value that carries it
spec_ref: ".agents/specifications/patterns/runtime/brand.spec.md#behavioral-expectations; .agents/specifications/patterns/runtime/brand.spec.md#input-consumption; .agents/specifications/patterns/runtime/brand.spec.md#expected-output"
---

# Brand pattern

## Requirement

Preconditions:

- A brand pattern names a symbol and is evaluated at an input position.

Expected behavior:

- `@Id` MUST succeed and consume one item when that item is the symbol `Id`,
  or when it carries `@Id`, including a string whose text is not an identifier
  and a number.
- The success value MUST be that same item. A branded item MUST still carry
  the brand.
- `@Id` MUST fail without consumption when the item is not that symbol and has
  no such brand, and at end of input.
- `@Id` MUST NOT parse or validate the item's text, and MUST NOT attach a brand.
- `string & @Id` MUST succeed only for a string that carries `@Id`.
- `@A @B` MUST match `[(brand {} @A), @B]`: an object that carries `@A`, then
  the symbol `B`.
- `{} & @A` MUST succeed for an object that carries `@A` and MUST fail for an
  unbranded object. `@A` alone MUST still match the symbol `A`.

Postconditions:

- Tests: `src/pattern/tests.rs`.
