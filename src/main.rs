use clap::{Parser, Subcommand};
use color_eyre::Result;
use color_eyre::eyre::Context;
use env_logger::Env;
use log::info;

mod cmds;
mod util;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
	#[command(subcommand)]
	cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
	// Intentionally in this order:
	Wipe(cmds::wipe::Wipe),
	Keep(cmds::keep::Keep),
	Tidy(cmds::tidy::Tidy),
}

fn main() -> Result<()> {
	let begin = jiff::Timestamp::now();
	let env = Env::default().filter_or("FLEA_LOG", "info");

	color_eyre::install()?;
	env_logger::init_from_env(env);

	info!(version = env!("CARGO_PKG_VERSION"); "Fleathing");

	match Cli::parse().cmd {
		Cmd::Wipe(args) => cmds::wipe::run(args).context("while running wipe")?,
		Cmd::Keep(args) => cmds::keep::run(args).context("while running keep")?,
		Cmd::Tidy(args) => cmds::tidy::run(args).context("while running tidy")?,
	}

	let end = jiff::Timestamp::now();
	let time = end
		.since(begin)
		.context("operation was too fast to measure")?
		.get_milliseconds();

	info!(time_ms = time; "Done");

	Ok(())
}
