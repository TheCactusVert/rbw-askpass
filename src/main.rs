use std::collections::HashMap;

use anyhow::Result;
use clap::Parser;
use rpassword::prompt_password;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct Config {
    prompts: HashMap<String, String>,
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    prompt: String,
}

fn main() -> Result<()> {
    let args = Cli::parse();

    let input: String = std::fs::read_to_string("config.toml")?;
    let conf: Config = toml::from_str(&input)?;

    let password = if let Some(password) = conf.prompts.get(&args.prompt) {
        password
    } else {
        &prompt_password(&args.prompt)?
    };

    println!("{password}");

    Ok(())
}
