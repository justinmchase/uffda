---
id: rule-decorators-008
title: A symbol-returning decorator brands a successful rule match
spec_ref: ".agents/specifications/runtime/brands.spec.md#decorator-branding; .agents/specifications/runtime/rule-metadata.spec.md#boundary-non-goal-for-this-chapter"
---

# Decorator branding

## Requirement

Preconditions:

- A rule has a decorator whose expression evaluates to a global registry symbol.
- The rule is matched against an input.

Expected behavior:

- When the rule matches, the matched value MUST carry that symbol and MUST keep
  the same raw value. A string rule still matches a string.
- A decorator whose result is not a symbol MUST NOT add a brand.
- A failed match MUST NOT yield a branded value.
- Whether the rule matches MUST NOT depend on the decorator.

Postconditions:

- Tests: `src/runtime/tests.rs`.
