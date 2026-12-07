use pest_derive::Parser;

#[allow(dead_code)]
#[derive(Parser)]
#[grammar = "insects.pest"]
struct InsectParser;

pub type ParseError = pest::error::Error<Rule>;

pub fn parse(_input: &str) -> Result<(), ParseError> {
    todo!("recognize an ant")
}
