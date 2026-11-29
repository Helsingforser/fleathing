{
	description = "A tool for BTRFS impermanent setups";
	outputs = inputs': let
		inputs = inputs' // import ./.tack;
		self = inputs'.self // {inherit inputs;};
		inherit (inputs) flake-parts;
	in
		flake-parts.lib.mkFlake {inherit inputs self;} {
			systems = [
				"x86_64-linux"
				"aarch64-linux"
			];

			perSystem = {
				pkgs,
				inputs',
				self',
				...
			}: let
				fenix = inputs'.fenix.packages.fromManifestFile inputs.rust-manifest;
				crane = inputs.crane.mkLib pkgs;
				toolchain = fenix.minimalToolchain;
				rsBuilder = crane.overrideToolchain toolchain;
			in {
				packages.default = self'.packages.fleathing;
				packages.fleathing = rsBuilder.buildPackage {src = ./.;};

				devShells.default =
					pkgs.mkShell {
						packages = [
							toolchain
							pkgs.tack
						];
					};
			};
		};
}
