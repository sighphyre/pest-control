use pest::Parser;
use pest::iterators::Pair;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "insects.pest"]
struct InsectParser;

pub type ParseError = pest::error::Error<Rule>;

pub fn score(input: &str) -> Result<i32, ParseError> {
    let entry = InsectParser::parse(Rule::input, input)?.next().unwrap();
    let body = entry.into_inner().next().unwrap();

    let total = match body.as_rule() {
        Rule::list => body
            .into_inner()
            .map(|insect| insect_score(insect.as_rule()))
            .sum(),
        Rule::expression => score_expression(body),
        _ => unreachable!("expected a list or expression"),
    };

    Ok(total)
}

fn score_expression(_expression: Pair<'_, Rule>) -> i32 {
    todo!("evaluate a Pratt expression")
}

fn insect_score(rule: Rule) -> i32 {
    match rule {
        Rule::ant => 1,
        Rule::cockroach => 2,
        Rule::wasp => 3,
        Rule::bee => -1,
        _ => unreachable!("expected an insect rule"),
    }
}

pub struct Context<'a> {
    pub area: &'a str,
    pub is_holiday: bool,
}

pub type Scorer = Box<dyn Fn(&Context<'_>) -> i32>;

pub fn scorer(input: &str) -> Result<Scorer, ParseError> {
    let total = score(input)?;
    Ok(Box::new(move |context| {
        let area_multiplier = if context.area == "USA" { 2 } else { 1 };
        let holiday_multiplier = if context.is_holiday { 2 } else { 1 };
        total * area_multiplier * holiday_multiplier
    }))
}
