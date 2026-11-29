# Value brands

This chapter defines nominal brands on runtime values: a global registry symbol
attached to a value, checked by a pattern, and added by `(brand)` or by a
decorator whose result is a symbol.

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Definitions

- A **brand** is a global registry symbol attached to a runtime value. The
  symbol's key is the identifier in `@Identifier`, `(symbol "Identifier")`, and
  the codec forms `s"Identifier"` and `@symbol"Identifier"`.
- A value **carries** a brand when that symbol is attached to it. A value MAY
  carry any number of brands. Attaching a symbol the value already carries
  leaves the value unchanged.
- The **raw value** is the value with its brands ignored: its type, content,
  and provenance. Equality, type tests, arithmetic, and codec encoding observe
  the raw value.

## Attaching a brand

- `(brand value symbol)` MUST return `value` with `symbol` attached.
- `symbol` MUST be a global registry symbol. Any other argument, or any call
  that does not pass exactly two arguments, MUST fail.
- The result MUST be the same raw value. Its runtime type MUST NOT change.
  Branding a string MUST leave a string; branding MUST be possible for every
  runtime value, including values that are not objects.
- Brands MUST NOT be object properties. Reading, enumerating, or comparing the
  raw value MUST NOT reveal them. Strict equality MUST ignore brands.
- A function MAY brand a value while constructing an instance by calling
  `(brand)`. The call is ordinary: it has no hidden access to the current
  match, rule, or module.

## Propagation

- Carrying a value MUST keep its brands. Binding it, returning it, storing it
  in a container, and `(id value)` all carry it.
- Attaching a further brand MUST keep every brand the value already carried.
  The previous value is unchanged.
- A value produced by recombination MUST carry no brands. `(add)` and string
  concatenation, including `(join)`, produce a new value. Brands on the inputs
  stay on those inputs and MUST NOT be copied onto the result.
- Host unwrapping that removes provenance MUST also drop brands. The data codec
  drops them separately, as
  [brands are not codec data](../data-codec/values.spec.md#brands-are-not-codec-data)
  specifies.

## Brand pattern

The pattern contract is [brand pattern](../patterns/runtime/brand.spec.md).
`@Identifier` matches the symbol `Identifier`, or a value that already carries
that brand. It does not attach a brand, and it does not parse or validate the
value's text. `string & @Id` requires both the string type and the brand.
`{} & @A` requires an object that carries the brand. `@A` alone also matches
the symbol `A`.

A reserved rule name is referenced with a backslash, as in `\any`. `@` is not
that escape. See
[brand patterns](../languages/pattern-syntax/grammar.spec.md#brand-patterns).

## Decorator branding

- When a rule's pattern matches, each decorator on that rule whose result is a
  global registry symbol MUST attach that symbol to the matched value.
- A decorator whose result is not a symbol MUST NOT attach a brand.
- A failed match MUST NOT produce a branded value.
- Decorator branding MUST NOT change whether the rule matches or what raw value
  it produces. It is not declaration rewriting. Attribute arguments, `this`,
  and metadata recording stay as
  [rule metadata](./rule-metadata.spec.md) specifies.
- A decorator MAY also call `(brand)` on a value its own parameter pattern
  bound. That call brands the value the call returns. It does not, by itself,
  brand the decorated rule's match.

## Why this design

Brands name a value without changing its data. An identifier can stay a string,
so storage and equality keep working, and `@Id` still rejects a string that was
never branded. Recombination drops brands because the result is new data, not
a copy of one input. The codec drops them because a brand is not a native
value; the program that reads the data brands it again by matching.
