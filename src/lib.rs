use pest_derive::Parser;

#[allow(dead_code)]
#[derive(Parser)]
#[grammar = "insects.pest"]
struct InsectParser;

pub type ParseError = pest::error::Error<Rule>;

pub fn catch(_input: &str) -> Result<bool, ParseError> {
    todo!("return the catch result")
}
