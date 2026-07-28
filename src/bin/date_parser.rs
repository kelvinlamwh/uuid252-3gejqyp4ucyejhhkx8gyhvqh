use nom::Parser;
use chrono::{DateTime, Utc};

pub(crate) fn timestamp_entry(input: &str) -> nom::IResult<&str, DateTime<Utc>> {
    use nom::branch::alt;

    let parser_alts = (
        try_now,
        try_epoch,
        try_dateparse,
    );

    alt(parser_alts).parse(input)
}

fn try_now(input: &str) -> nom::IResult<&str, DateTime<Utc>> {
    use nom::{
        bytes::complete::tag_no_case,
        sequence::terminated,
        combinator::{eof, value},
    };

    let body = terminated(tag_no_case("now"), eof);

    value(Utc::now(), body).parse(input)
}

fn try_epoch(input: &str) -> nom::IResult<&str, DateTime<Utc>> {
    use nom::{
        bytes::complete::tag,
        character::complete::digit1,
        sequence::delimited,
        combinator::{map_res, eof},
    };

    let body = delimited(tag("@"), digit1, eof);

    map_res(body, dateparser::parse).parse(input)
}

fn try_dateparse(input: &str) -> nom::IResult<&str, DateTime<Utc>> {
    use nom::{
        Parser,
        combinator::{map_res, rest},
    };

    map_res(rest, dateparser::parse).parse(input)
}
