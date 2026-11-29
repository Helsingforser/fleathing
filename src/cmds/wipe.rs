use clap::Args;
use log::info;

use crate::util::svol::Subvol;
use color_eyre::Result;
use color_eyre::eyre::Context;

/// Snapshot a subvolume on top of another subvolume.
///
/// The overwritten subvolume is deleted forever if not backed up with e.g.
/// `fleathing keep`.
#[derive(Args)]
pub struct Wipe {
	/// The subvolume to snapshot (e.g. "@null").
	#[arg(short, long, value_name = "subvolume", env = "FLEA_WIPE_CLEAN")]
	clean: String,

	/// The subvolume to overwrite (e.g. "@root").
	#[arg(short, long, value_name = "subvolume", env = "FLEA_WIPE_DIRTY")]
	dirty: String,
}

pub fn run(args: Wipe) -> Result<()> {
	let clean = Subvol::find(&args.clean)?;
	let dirty = Subvol::find(&args.dirty)?;
	let clean_path = clean.path().to_owned();
	let dirty_path = dirty.path().to_owned();

	info!(clean:? = clean.path(), dirty:? = dirty.path(); "Run wipe");

	dirty
		.destroy()
		.context(format!("while recursively wiping dirty subvolume {:?}", dirty_path))?;
	clean
		.snapshot(&dirty_path, false)
		.context(format!("while trying to snapshot clean subvolume {:?}", clean_path))?;

	Ok(())
}
