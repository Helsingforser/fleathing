use std::path::{Path, PathBuf};

use color_eyre::Result;
use color_eyre::eyre::{Context, eyre};
use jiff::ZonedDateTime;
use libbtrfs::Flags;
use libbtrfs::subvol::{self, SubvolInfo};
use log::{debug, error, info, trace};

pub struct Subvol {
	path: PathBuf,
	name: String, // Gettable from info but checked to be a valid string here
	info: SubvolInfo,
}

pub struct KeptSubvol {
	pub time: ZonedDateTime,
	pub svol: Subvol,
}

impl Subvol {
	pub fn new(path: impl Into<PathBuf>, info: SubvolInfo) -> Result<Self> {
		let path = path.into();
		let name = info
			.name()
			.to_str()
			.ok_or(eyre!("path is not valid UTF-8"))
			.context(format!("while trying to open subvolume at {:?}", path))?
			.to_owned();

		Ok(Self { path, name, info })
	}

	pub fn find(path: impl Into<PathBuf>) -> Result<Self> {
		let path = path.into();

		debug!(path = path.to_string_lossy(); "Get subvolume info");
		let info = subvol::get_info(&path).context(format!("while trying to open subvolume at {:?}", path))?;
		trace!(path = path.to_string_lossy(); "Got subvolume info");

		Self::new(path, info)
	}

	pub fn name(&self) -> &str {
		&self.name
	}

	pub fn path(&self) -> &Path {
		&self.path
	}

	pub fn id(&self) -> u64 {
		self.info.treeid()
	}

	pub fn destroy(self) -> Result<()> {
		info!(path:? = self.path; "Destroy subvolume");

		subvol::destroy_all(&self.path, |p, err| match p {
			None => error!(path:? = self.path, err:?; "could not open the subvolume"),
			Some(p) => error!(path:? = p, parent:? = self.path, err:?; "could not destroy child subvolume"),
		})
		.context(format!("while destroying subvolume {:?}", &self.path))?;

		trace!(path:? = self.path; "Destroyed subvolume");
		Ok(())
	}

	pub fn snapshot(&self, into: &Path, readonly: bool) -> Result<()> {
		info!(from:? = self.path, into:? = into, readonly; "Make snapshot");

		subvol::snap::create::<&Path, &Path>(
			self.path.as_ref(), // Must call as_ref here because of an (apparent) type bug in libbtrfs
			into,
			readonly,
		)
		.context(format!(
			"while trying to snapshot subvolume {:?} into {:?}",
			self.path, into
		))?;

		trace!(from:? = self.path, into:? = into, readonly; "Made snapshot");
		Ok(())
	}

	pub fn children(self) -> Result<Vec<KeptSubvol>> {
		debug!(path:? = self.path(); "List children");

		let svols: Vec<_> = subvol::iter(&self.path, Flags::GET_PATH)?
			.collect::<Result<_, _>>()
			.context(format!("while iterating child subvolumes of {:?}", self.path))?;

		debug!(path:? = self.path(), num = svols.len(); "Filter children");

		let mut svols: Vec<_> = svols
			.into_iter()
			.filter_map(|item| {
				let path: PathBuf = item.path().into();
				if let Some((name, time)) = path.to_string_lossy().rsplit_once("::")
					&& let Some(time) = time.parse::<ZonedDateTime>().ok()
					&& name.starts_with("flea::")
				{
					trace!(path:?; "+ Take");

					let kept = item
						.get_info()
						.context(format!("while opening child subvolume at {:?}", path))
						.and_then(|info| Self::new(path, info))
						.map(|svol| KeptSubvol { time, svol });

					Some(kept)
				} else {
					trace!(path:?; "- Skip");
					None
				}
			})
			.collect::<Result<_, _>>()?;

		trace!(path:? = self.path; "Sort children");
		svols.sort_by_key(|s| s.time.timestamp()); // Oldest first
		for (idx, vol) in svols.iter().enumerate() {
			trace!(path:? = vol.svol.path(), idx; "+ Sorted");
		}

		Ok(svols)
	}
}

impl Eq for Subvol {}
impl PartialEq for Subvol {
	fn eq(&self, other: &Self) -> bool {
		self.id() == other.id()
	}
}
