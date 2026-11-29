# Brand pattern

This chapter defines the `@Identifier` brand check.

## Conventions

Normative key words in this chapter use the conventions defined in the
[Patterns specification](../../patterns.spec.md#conventions).

## Logical purpose

The brand pattern matches one input item when that item is the named symbol,
or when it already carries that brand. The brand model is
[value brands](../../runtime/brands.spec.md).

## Behavioral expectations

- A brand pattern MUST inspect the current input position.
- If no input item is available, the brand pattern MUST fail.
- The current item MUST match when it is the symbol named by the pattern, or
  when it already carries that brand. The test MUST NOT parse, decode, or
  otherwise validate the item's text or structure.
- The match MUST succeed for the symbol itself and for any other value that
  carries the brand, whatever that value's runtime type and content.
- If the item is not that symbol and does not carry that brand, the brand
  pattern MUST fail.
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
  `{} & @A` is the tighter object form: an object that carries `@A`. `@A`
  alone still matches the symbol `A` and any other value branded `A`.
- A sequence of brand patterns matches one item each. `@A @B` matches
  `[(brand {} @A), @B]`: an object that carries `@A`, then the symbol `B`.
- Conjunction evaluates both children at the same input, as
  [and](./and.spec.md) specifies. The brand check does not consume a second
  item.

## Examples

### A branded string

`(brand "user-1" @Id)` matched with `@Id` succeeds with `"user-1"`.
`"user-1"` without the brand fails. `"not-an-id"` with the brand succeeds:
`@Id` does not inspect the characters.

### The symbol itself

`@A` succeeds for the symbol `A` and for `(brand "not-an-id" @A)`. It fails
for an unbranded string.

### Type and brand

`string & @Id` succeeds for a branded string and fails for a branded number
and for an unbranded string. `{} & @A` succeeds for `(brand {} @A)` and fails
for an unbranded object. `@A @B` succeeds for `[(brand {} @A), @B]`.
