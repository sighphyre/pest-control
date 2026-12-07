use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "insects.pest"]
struct InsectParser;

pub type ParseError = pest::error::Error<Rule>;

pub fn parse(input: &str) -> Result<(), ParseError> {
    InsectParser::parse(Rule::input, input)?;
    Ok(())
}
