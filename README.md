# pest-control

Six small Rust exercises using Pest. Start by recognizing an insect, then turn parsed input
into scores, reusable closures, and arithmetic expressions with operator precedence.

For an introduction to grammars and parsers, read the [Pest book](https://pest.rs/book/intro.html#about-this-book).

You'll need a Rust toolchain with Cargo and support for the 2024 edition.
Cargo uses the lockfile on the exercise branches to install dependencies.

| Step | Exercise branch | Topic |
| --- | --- | --- |
| 1 | `exercise/01-recognize-ant` | Recognize an ant |
| 2 | `exercise/02-return-catch-result` | Return a catch result |
| 3 | `exercise/03-score-a-list` | Score a list |
| 4 | `exercise/04-return-a-scorer` | Return a scorer |
| 5 | `exercise/05-pass-in-context` | Pass in context |
| 6 | `exercise/06-add-pratt-parsing` | Add Pratt parsing |

## Git workflow

Create a personal branch from an exercise scaffold so you can commit your work locally.
For Step 1, run these commands from the repository root.

```sh
git switch -c my/01-recognize-ant exercise/01-recognize-ant
cargo test --locked
```

The exercise starts with failing tests. Follow the branch README and rerun the tests
after your changes. Commit or stash your work before switching to another exercise.
Each new exercise already includes the previous step's solution.

To inspect the Step 1 solution, show the parent of the Step 2 scaffold.

```sh
git show exercise/02-return-catch-result^
```

Use the same pattern for Steps 2–5. For Step 6, run `git show solutions/final`.
Return to this overview with `git switch main`.
