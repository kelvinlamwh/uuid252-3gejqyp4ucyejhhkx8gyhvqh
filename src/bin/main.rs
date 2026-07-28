use eyre::{Result as eResult, bail, eyre, WrapErr};
use clap::Parser;
use chrono::{DateTime, Utc};

mod cli;
mod date_parser;

pub fn main() -> eResult<()> {
    use uuid252::{to_base36, uuid_epoch};

    let args = cli::Cli::parse();
    color_eyre::install()?;

    if args.payload.is_some() {
        bail!("--payload is not implemented yet");
    }

    let ts = handle_timestamp(args.timestamp)?;
    let uuid = uuid_epoch(ts);

    if args.uuid_only {
        println!("{}", uuid);
    } else {
        println!("{}", to_base36(&uuid));
    }

    Ok(())
}

fn handle_timestamp(input: String) -> eResult<DateTime<Utc>> {
    use nom::Finish;

    let parser_result = date_parser::timestamp_entry(&input);

    match parser_result.finish() {
        Ok(("", ts)) => Ok(ts),
        Ok((remainder, ts)) => bail!("Unconsumed remainder: [{} | {}]", ts, remainder),
        Err(or) => { Err(eyre!(or.cloned())).wrap_err("Failed to parse timestamp") },
    }
}
