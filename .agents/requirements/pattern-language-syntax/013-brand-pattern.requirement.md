---
id: pattern-language-syntax-013
title: "@Identifier is a brand pattern, and a backslash escapes a rule name"
spec_ref: ".agents/specifications/languages/pattern-syntax/grammar.spec.md#brand-patterns"
---

# Brand pattern syntax

## Requirement

Preconditions:

- A pattern body is parsed by `PatternLang`.

Expected behavior:

- `@Id` MUST project `{ kind: "brand", symbol: "Id" }`.
- `@any` MUST project `{ kind: "brand", symbol: "any" }`. `@` MUST NOT escape
  a rule name.
- `string & @Id` MUST project an `and` node whose children are the `string`
  type pattern and that brand pattern.
- `\any` MUST project a rule reference named `any`.

Postconditions:

- Tests: `src/lang_tests/pattern.rs`.
