use clap::Args;
use color_eyre::eyre::eyre;
use color_eyre::{Result, Section};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use log::info;

use crate::util::svol::Subvol;

/// Make a snapshot of a subvolume for safekeeping.
///
/// The name will follow the format:
/// `flea::<Name>::<Timestamp in UTC>`
///
/// For example, a snapshot of a subvolume at `/mnt/@root`:
/// `flea::@root::2015-03-12T00:00:00+00:00[UTC]`
#[derive(Args)]
pub struct Keep {
	/// Path of the subvolume to snapshot (e.g. `/mnt/@root`).
	#[arg(short, long, value_name = "subvolume", env = "FLEA_KEEP_FROM")]
	from: String,

	/// Path of the subvolume storing snapshots (e.g. `/mnt/@baks`).
	#[arg(short, long, value_name = "subvolume", env = "FLEA_KEEP_INTO")]
	into: String,

	/// Print the would-be snapshot name instead of actually creating it.
	#[arg(short, long, env = "FLEA_MOCK")]
	mock: bool,
}

pub fn run(args: Keep) -> Result<()> {
	let now = Timestamp::now().to_zoned_datetime(TimeZone::UTC);

	let into = Subvol::find(args.into)?;
	let from = Subvol::find(args.from)?;

	info!(from:? = from.path(), into:? = into.path(); "Run keep");

	if from == into {
		Err(eyre!("refusing to snapshot subvolume into itself: \"{}\"", from.name())
			.suggestion("check that the `from` and `into` subvolumes are different"))?;
	}

	let name = format!("flea::{}::{}", from.name(), now);
	let into = into.path().join(&name);

	if args.mock {
		info!(from:? = from.path(), into:?; "Would make snapshot");
	} else {
		from.snapshot(&into, true)?;
	}

	Ok(())
}
