# Step 5 · Pass in context

Update the scorer so the boxed closure accepts a `&Context`. The context has an
`area` string and an `is_holiday` flag. Double the score when the area is exactly
`USA`, and double it again if `is_holiday` is true.

For an input that scores 3, the same closure should return 3 for a regular day
outside the USA, 6 for a regular day in the USA, 6 for a holiday outside the USA,
and 12 for a holiday in the USA. Invalid input still fails when creating the scorer.

## Run the tests

```sh
cargo test --locked
```
