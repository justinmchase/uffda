---
id: pattern-language-syntax-013
title: A non-reserved @Identifier is a brand pattern
spec_ref: ".agents/specifications/languages/pattern-syntax/grammar.spec.md#brand-patterns"
---

# Brand pattern syntax

## Requirement

Preconditions:

- A pattern body is parsed by `PatternLang`.

Expected behavior:

- `@Id` MUST project `{ kind: "brand", symbol: "Id" }`.
- `string & @Id` MUST project an `and` node whose children are the `string`
  type pattern and that brand pattern.
- `@any` MUST still project a rule reference named `any`. `@` followed by a
  pattern reserved word MUST NOT project a brand pattern.

Postconditions:

- Tests: `src/lang_tests/pattern.rs`.
