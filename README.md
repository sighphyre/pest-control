# Step 1 · Recognize an ant

Implement `parse` and finish the `input` rule in `src/insects.pest`. Recognize the whole
input as the exact string `ant`. Use the `pest::Parser` trait to call the parser.
Return `Ok(())` for `ant` and a Pest parse error for
`fireant`, `ants`, and `bees`.

## Run the tests

```sh
cargo test --locked
```
