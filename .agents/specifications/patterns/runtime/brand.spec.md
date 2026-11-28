# Brand pattern

This chapter defines the `@Identifier` brand check.

## Conventions

Normative key words in this chapter use the conventions defined in the
[Patterns specification](../../patterns.spec.md#conventions).

## Logical purpose

The brand pattern matches one input item when that item already carries the
named brand. The brand model is
[value brands](../../runtime/brands.spec.md).

## Behavioral expectations

- A brand pattern MUST inspect the current input position.
- If no input item is available, the brand pattern MUST fail.
- The current item MUST be tested for the brand named by the pattern's symbol.
  The test MUST NOT parse, decode, or otherwise validate the item's text or
  structure.
- If the item carries that brand, the brand pattern MUST succeed, whatever the
  item's runtime type and content.
- If the item does not carry that brand, the brand pattern MUST fail.
- The brand pattern MUST NOT attach a brand. Attachment is `(brand)` or
  [decorator branding](../../runtime/brands.spec.md#decorator-branding).

## Input consumption

- A brand pattern MUST consume exactly one input item when it succeeds.
- A brand pattern MUST NOT consume input when it fails.
- A brand pattern MUST fail without consumption at end-of-input.

## Expected output

- On success, the brand pattern MUST report the consumed input item, still
  carrying its brands, as its output value.
- On failure, the brand pattern MUST report failure output.

## Error conditions

- The brand pattern itself does not introduce new error states.

## Side effects

- The brand pattern MUST NOT produce externally observable side effects beyond
  its match result and resulting matching context.

## Composition intent

- The brand pattern SHOULD be composed with a type or shape pattern when the
  author wants both. `string & @Id` matches a string that carries `@Id` and
  does not accept a non-string that carries `@Id`, nor a string that does not.
- Conjunction evaluates both children at the same input, as
  [and](./and.spec.md) specifies. The brand check does not consume a second
  item.

## Examples

### A branded string

`(brand "user-1" @Id)` matched with `@Id` succeeds with `"user-1"`.
`"user-1"` without the brand fails. `"not-an-id"` with the brand succeeds:
`@Id` does not inspect the characters.

### Type and brand

`string & @Id` succeeds for a branded string and fails for a branded number
and for an unbranded string.
