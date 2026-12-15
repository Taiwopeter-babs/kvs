use clap::{Arg, ArgMatches, Command};
use kvs::{KvStore, KvsError::KeyNotFound};
use std::{env::current_dir, error::Error, process::exit};

fn main() -> Result<(), Box<dyn Error>> {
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
        Some(("set", matches)) => {
            let key_opt = get_id_value(&matches, "KEY");
            let value_opt = get_id_value(&matches, "VALUE");

            match (key_opt, value_opt) {
                (Some(key), Some(value)) => {
                    let mut store = KvStore::open(current_dir()?)?;
                    store.set(key, value)?;

                    Ok(())
                }
                _ => {
                    eprintln!("Invalid arguments");
                    exit(1)
                }
            }
        }
        Some(("get", matches)) => match get_id_value(&matches, "KEY") {
            Some(key) => {
                let mut store = KvStore::open(current_dir()?)?;

                if let Some(value) = store.get(key)? {
                    println!("{}", value);
                } else {
                    eprintln!("Key Not Found");
                    exit(1)
                }

                Ok(())
            }
            _ => {
                eprintln!("Invalid arguments");
                exit(1)
            }
        },
        Some(("rm", matches)) => match get_id_value(&matches, "KEY") {
            Some(key) => {
                let mut store = KvStore::open(current_dir()?)?;

                match store.remove(key) {
                    Ok(()) => Ok(()),
                    Err(KeyNotFound) => {
                        eprintln!("Key Not Found");
                        exit(1)
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        exit(1)
                    }
                }
            }
            _ => {
                eprintln!("Invalid Arguments");
                exit(1)
            }
        },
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

fn get_id_value<'a>(matches: &ArgMatches, id: &str) -> Option<String> {
    let id_res = matches.try_get_one::<String>(id);

    match id_res {
        Ok(id_res_opt) => {
            if let Some(id_val) = id_res_opt {
                Some(id_val.to_owned())
            } else {
                None
            }
        }
        _ => None,
    }
}
