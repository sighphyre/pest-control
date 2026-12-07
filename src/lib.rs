use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "insects.pest"]
struct InsectParser;

pub type ParseError = pest::error::Error<Rule>;

pub fn catch(input: &str) -> Result<bool, ParseError> {
    let entry = InsectParser::parse(Rule::input, input)?.next().unwrap();
    let insect = entry.into_inner().next().unwrap();
    let kind = insect.into_inner().next().unwrap();
    Ok(kind.as_rule() == Rule::ant)
}
