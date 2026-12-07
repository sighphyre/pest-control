# Step 6 · Add Pratt parsing

Extend the scorer to accept expressions made of insects, `+`, `*`, and parentheses.
Use Pest's `PrattParser` with left-associative operators. Multiplication binds tighter
than addition, and parentheses group a subexpression. Keep the comma-separated list
syntax from earlier steps as another valid input.

With neither context multiplier active, `ant + cockroach * wasp` scores 7 and
`(ant + cockroach) * wasp` scores 9. Apply the existing context multipliers once
to the result of the whole expression. A USA holiday gives 28 and 36 respectively.
Invalid expressions give a Pest parse error when creating the scorer.

Extend the grammar to produce an expression's operands and operators in source
order. Then implement `score_expression` to evaluate those pairs, including
grouped expressions.

## Run the tests

```sh
cargo test --locked
```
