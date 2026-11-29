use clap::Args;
use color_eyre::Result;
use color_eyre::eyre::{Context, eyre};
use log::info;

use crate::util::svol::Subvol;
use crate::util::time;

/// Permanently delete snapshots from the safekeeping subvolume.
///
/// This command does not do anything unless either `--keep` or `--time`
/// are specified:
/// - `--keep n` keeps a minimum of `n` most recent snapshots.
/// - `--time t` keeps only the snapshots more recent than `t`.
///   - The format of `t` can be e.g.:
///     - "1w 2d 5h" (a span of time)
///     - "1426118400" (unix epoch in seconds)
///     - "2015-03-12T00:00:00+00:00[Europe/London]" (RFC 9557)
///     - "2015-03-12T00:00:00" (assumed to be UTC)
///     - See the exact formats available at:
///       - https://docs.rs/jiff/1.0.3/jiff/fmt/friendly/
///       - https://docs.rs/jiff/1.0.3/jiff/fmt/temporal/
///         (Date, DateTime, Timestamp, ZonedDateTime)
///
/// Using both options at the same time picks the more conservative one:
/// to delete all snapshots, pass `--keep 0` without a `--time` flag.
///
/// Fleathing decides the cutoff time first, before listing the snapshots.
/// This means that snapshots created right after fleathing begins tidying
/// SHOULD not be deleted. However, race conditions are difficult to reason
/// about and no guarantees are made. It is your responsibility to make sure
/// tidying has stopped before creating new snapshots lest they be deleted.
#[derive(Args)]
#[clap(verbatim_doc_comment)] // Clap doesn't like newlines
pub struct Tidy {
	/// The subvolume holding the snapshots (e.g. "@baks").
	#[arg(short, long, value_name = "subvolume", env = "FLEA_TIDY_FROM")]
	from: String,

	/// Keep a minimum of this many snapshots.
	#[arg(short, long, value_name = "count", env = "FLEA_TIDY_KEEP")]
	keep: Option<usize>,

	/// Keep snapshots newer than this.
	#[arg(short, long, value_name = "interval", env = "FLEA_TIDY_TIME")]
	time: Option<String>,

	/// Print a list of the selected snapshots instead of deleting them.
	#[arg(short, long, env = "FLEA_MOCK")]
	mock: bool,
}

pub fn run(args: Tidy) -> Result<()> {
	let now = jiff::ZonedDateTime::now();
	let from = Subvol::find(args.from)?;

	if args.keep.is_none() && args.time.is_none() {
		Err(eyre!("neither `--keep` or `--time` was specified"))?
	}

	let keep = args.keep.unwrap_or(0);
	let time = args
		.time
		.map(|t| time::parse(&t))
		.transpose()
		.context("could not parse `--time` argument")
		.context("refusing to do a dangerous operation without understanding arguments")?
		.unwrap_or(now);

	info!(from:? = from.path(), mock = args.mock, keep, time:?; "Run tidy");

	let baks = from.children()?;
	let take = baks.len().saturating_sub(keep);
	let cull = baks
		.iter()
		.take(take)
		.take_while(|svol| svol.time < time)
		.collect::<Vec<_>>();

	info!(num = baks.len(), take, time:?, cull = cull.len(); "Cull children");
	for bak in cull {
		info!(path:? = bak.svol.path(); "- Cull");
	}

	Ok(())
}
