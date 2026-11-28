---
id: data-codec-009
title: Codec write and read drop brands
spec_ref: ".agents/specifications/data-codec/values.spec.md#brands-are-not-codec-data"
---

# Brands do not survive the codec

## Requirement

Preconditions:

- A runtime value carries a brand.
- `to_codec` and `from_codec` are the default codec globals.

Expected behavior:

- `to_codec` of a branded string MUST return the same canonical text as
  `to_codec` of that string without the brand. The text MUST NOT contain a
  brand tag.
- `from_codec` of that text MUST return the raw string and MUST NOT carry the
  brand.

Postconditions:

- Tests: `src/globals/tests.rs`.
