# Step 3 · Score a list

Implement `score` for one or more comma-separated insects. Sum the scores for
`ant` (1), `cockroach` (2), `wasp` (3), and `bee` (-1).
For example, `ant, cockroach, wasp, bee` scores 5.

Allow whitespace around items and commas. Return a Pest parse error if any item
is unknown or missing, including an empty list or a trailing comma. Extend the
grammar before turning the parsed insects into a total.

## Run the tests

```sh
cargo test --locked
```
