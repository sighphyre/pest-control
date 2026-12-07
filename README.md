# Step 4 · Return a scorer

Implement `scorer` so it returns a boxed `Fn() -> i32`. Reuse the list syntax
and scores from Step 3. Callers should be able to call the same scorer repeatedly
and keep using it after the input string is dropped.

Return a Pest parse error immediately on invalid input. For example, `scorer("ant, moth")`
returns an error, while the scorer for `ant, wasp, bee` returns 3 on every call.

## Run the tests

```sh
cargo test --locked
```
