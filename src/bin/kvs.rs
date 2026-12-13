use clap::{Arg, Command};
use std::process::exit;

fn main() {
    let matches = Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .author(env!("CARGO_PKG_AUTHORS"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .disable_help_subcommand(true)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(set_subcommand())
        .subcommand(get_subcommand())
        .subcommand(remove_subcommand())
        .get_matches();

    match matches.subcommand() {
        Some(("set", _sub_match)) => {
            eprintln!("unimplemented");
            exit(1)
        }
        Some(("get", _sub_match)) => {
            eprintln!("unimplemented");
            exit(1)
        }
        Some(("rm", _sub_match)) => {
            eprintln!("unimplemented");
            exit(1)
        }
        _ => unreachable!(),
    }
}

fn set_subcommand() -> Command {
    Command::new("set")
        .about("Set the value of a string key to a string")
        .arg(Arg::new("KEY").help("A string key").required(true))
        .arg(
            Arg::new("VALUE")
                .help("The string value of the key")
                .required(true),
        )
}

fn get_subcommand() -> Command {
    Command::new("get")
        .about("Get the value of a string key")
        .arg(Arg::new("KEY").help("A string key").required(true))
}

fn remove_subcommand() -> Command {
    Command::new("rm")
        .about("Remove a given key")
        .arg(Arg::new("KEY").help("A string key").required(true))
}
