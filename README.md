# Step 2 · Return a catch result

Extend the grammar to recognize `ant` and `bee`, then implement `catch`.
A successful parse gives `Ok(true)` for an ant and `Ok(false)` for a bee.
Unknown insects, partial matches, and empty input give a Pest parse error.

## Run the tests

```sh
cargo test --locked
```
