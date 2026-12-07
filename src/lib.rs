use pest_derive::Parser;

#[allow(dead_code)]
#[derive(Parser)]
#[grammar = "insects.pest"]
struct InsectParser;

pub type ParseError = pest::error::Error<Rule>;

pub fn score(_input: &str) -> Result<i32, ParseError> {
    todo!("score a list of insects")
}
